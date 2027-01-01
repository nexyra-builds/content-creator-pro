//! CC-93 · Add live Ken Burns pan and pointer-follow modes
//! Assignment: planning/tickets/CC-93.md
//! Prerequisites: CC-90, CC-92

use creator_contracts::{Failure, TaskContext, domain::*};

/// One bounded geometry plan shared by the guide, duration readout and renderer.
#[derive(Debug)]
pub struct PanPlan {
    pub legs: Vec<(f64, f64, [f64; 4], [f64; 4])>,
    pub seconds: f64,
    pub travel_seconds: f64,
    pub anchors: Vec<f64>,
}

/// CC-93 · Add live Ken Burns pan and pointer-follow modes
///
/// Smooth movement must react to meaningful changes rather than cursor jitter.
///
/// Users can pan between two areas on moving footage or follow a recorded pointer automatically.
///
/// # Implementation checklist
/// - [ ] `CC-93.01` Store editable start and destination rectangles with interpolation in content coordinates.
/// - [ ] `CC-93.02` Keep sampling live footage throughout the move.
/// - [ ] `CC-93.03` Filter pointer-follow targets with a dead zone, hysteresis and configurable strength.
/// - [ ] `CC-93.04` Glide to the next target without losing context or exceeding crop bounds.
/// - [ ] `CC-93.05` Limit motion blur to preserve small text and allow bypass.
/// - [ ] `CC-93.06` Offer fixed or manual pan when telemetry is missing.
///
/// # Required behavior and failure handling
/// Pan from menu to result and replay jitter near a dead-zone edge. Verify no shaking, frozen frames or claim of recorded clicks on flattened media.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
/// The manual camera uses the same cubic coefficients for the viewer guide
/// and both render routes. Return (start, end, x polynomial, y polynomial)
/// in normalized path time. Allocate time by screen distance, never by clicks.
pub fn plan_live_pan(
    ctx: &TaskContext,
    camera: &CameraMove,
    aspect: f64,
) -> Result<PanPlan, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-93"));
    }
    if !(1..=64).contains(&camera.points.len()) || !aspect.is_finite() || aspect<=0. {
        return Err(Failure::Invalid("Choose a camera target."));
    }
    let mut points:Vec<_>=camera.points.iter().map(|p|p.map(|x|f64::from(x)/10000.)).collect();
    if camera.mode == CameraMode::KenBurns && let Some(speed) = camera.scan_speed {
        if !(1..=1200).contains(&speed) || !(100..=800).contains(&camera.zoom) {
            return Err(Failure::Invalid("Check camera speed and zoom."));
        }
        let zoom = f64::from(camera.zoom) / 100.;
        if zoom <= 1. {
            return Err(Failure::Invalid("Zoom in to pan across the picture."));
        }
        // Interpolate the actual clicked pivots. At zoom z, pivot p maps to
        // crop origin (1 - 1/z) * p: every point is inside the picture, even
        // near a corner. Clamping centers first collapsed entire edge runs.
        // The projected displacement is (z - 1) * dp screen widths.
        let norm = |p: [f64; 2]| p[0].hypot(p[1] / aspect) * (zoom - 1.);
        let diff = |a: [f64; 2], b: [f64; 2]| [a[0] - b[0], a[1] - b[1]];
        let mut indices = Vec::with_capacity(points.len());
        for i in 0..points.len() {
            let p = points[i];
            let count = indices.last().map_or(0, |&last: &usize| last + 1);
            let index = if count > 0 && norm(diff(p, points[count-1])) < 1e-8 { count-1 } else { count };
            points[index] = p;
            indices.push(index);
        }
        points.truncate(indices.last().unwrap() + 1);
        if points.len() < 2 {
            return Err(Failure::Invalid("Increase Zoom limit or move the anchors farther apart."));
        }
        let lengths: Vec<_> = points.windows(2).map(|p| norm(diff(p[1], p[0]))).collect();
        let mut tangents = vec![[0.; 2]; points.len()];
        for (i, t) in tangents.iter_mut().enumerate() {
            let prev = i.saturating_sub(1);
            let next = i.min(lengths.len()-1);
            let span = lengths[prev].max(lengths[next]);
            for j in 0..2 {
                let slope = |k: usize| (points[k+1][j] - points[k][j]) / lengths[k];
                let mut v = (slope(prev) + slope(next)) / 2.;
                // Bézier stays closer to each straight segment through turns.
                // Spline uses the full shared tangent for a broader arc.
                if camera.curve == CameraCurve::Smooth && prev != next {
                    v *= 0.55;
                }
                // A quintic with zero endpoint acceleration has inner controls
                // at 1/5 and 2/5 of the tangent. Bound both neighboring hulls.
                let p = points[i][j];
                let clearance = if i == 0 || i + 1 == points.len() {
                    1.
                } else { p.min(1. - p).max(0.) };
                let limit = 2.5 * clearance / span;
                t[j] = v.clamp(-limit, limit);
            }
        }
        let mut legs = Vec::new();
        let mut stops = vec![0.];
        let mut distance = 0.;
        for (i, &span) in lengths.iter().enumerate() {
            if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
                return Err(Failure::Cancelled("CC-93"));
            }
            let a = points[i];
            let delta = diff(points[i+1], a);
            if camera.curve == CameraCurve::Linear || points.len() == 2 {
                let axis = |j: usize| [a[j], delta[j], 0., 0.];
                legs.push((distance, distance + span, axis(0), axis(1)));
                distance += span;
            } else {
                // Join adjacent quintics with common derivatives, then invert a
                // local arc-length table once. Only compact cubics reach FFmpeg.
                let sample = |t: f64| {
                    let mut pos = a;
                    let mut d = [0.; 2];
                    for j in 0..2 {
                        let l = tangents[i][j] * span;
                        let r = tangents[i+1][j] * span;
                        let u = 10.*delta[j] - 6.*l - 4.*r;
                        let v = -15.*delta[j] + 8.*l + 7.*r;
                        let w = 6.*delta[j] - 3.*l - 3.*r;
                        pos[j] += t*(l + t*t*(u + t*(v + t*w)));
                        d[j] = l + t*t*(3.*u + t*(4.*v + t*5.*w));
                    }
                    let speed = norm(d).max(1e-12);
                    (pos, d.map(|v| v / speed))
                };
                let mut arc = [0.; 65];
                let mut prev = a;
                for k in 1..=64 {
                    let p = sample(k as f64 / 64.).0;
                    arc[k] = arc[k-1] + norm(diff(p, prev));
                    prev = p;
                }
                // Keep the expression tree bounded even with all 64 anchors.
                let parts = if camera.curve == CameraCurve::Spline { 8 } else { 6 };
                let step = arc[64] / parts as f64;
                let (mut p, mut left) = sample(0.);
                for k in 1..=parts {
                    let s = k as f64 * step;
                    let j = arc.partition_point(|&x| x < s).clamp(1, 64);
                    let f = ((s - arc[j-1]) / (arc[j] - arc[j-1]).max(1e-15)).clamp(0., 1.);
                    let (q, right) = if k == parts { sample(1.) } else { sample((j as f64 - 1. + f) / 64.) };
                    let axis = |j: usize| {
                        let d = q[j] - p[j];
                        let l = left[j] * step;
                        let r = right[j] * step;
                        [p[j], l, 3.*d - 2.*l - r, l + r - 2.*d]
                    };
                    legs.push((distance, distance + step, axis(0), axis(1)));
                    distance += step;
                    (p, left) = (q, right);
                }
            }
            stops.push(distance);
        }
        for (start, end, ..) in &mut legs {
            *start /= distance;
            *end /= distance;
        }
        // At the old default speed, a five-second move spent 84% of
        // its interval traversing the route. Reference = one screen width.
        // Keep distance independent of the stops. This preserves the route
        // and travel speed while adding a real hold at both ends and each turn.
        let travel_seconds = distance * (5. * 0.84) * 1200. / f64::from(speed);
        let seconds = travel_seconds + camera.pause_ticks.unwrap_or(0) as f64 / 48000. * indices.len() as f64;
        let anchors = indices.into_iter().map(|i| stops[i] / distance).collect();
        return Ok(PanPlan { legs, seconds, travel_seconds, anchors });
    }
    points.dedup();
    if points.len()==1 {
        let [x,y]=points[0];
        return Ok(PanPlan { legs: vec![(0.,1.,[x,0.,0.,0.],[y,0.,0.,0.])], seconds: 0., travel_seconds: 0., anchors: Vec::new() });
    }
    let mut times=vec![0.];
    let mut total=0.;
    for pair in points.windows(2) {
        total+=((pair[1][0]-pair[0][0])*aspect).hypot(pair[1][1]-pair[0][1]);
        times.push(total);
    }
    let mut result=Vec::with_capacity(points.len()-1);
    for i in 0..points.len()-1 {
        let axis=|j:usize| {
            let a=points[i][j];
            let b=points[i+1][j];
            let d=b-a;
            if camera.curve!=CameraCurve::Spline || points.len()==2 {
                return [a,d,0.,0.];
            }
            // Average unit directions on the distance clock so adjacent
            // legs share one velocity even around a right-angle corner.
            let tangent=|k:usize| {
                if k==0 || k+1==points.len(){return d;}
                let before=(points[k][j]-points[k-1][j])/(times[k]-times[k-1]);
                let after=(points[k+1][j]-points[k][j])/(times[k+1]-times[k]);
                (times[i+1]-times[i])*(before+after)*0.5
            };
            let l=tangent(i);
            let r=tangent(i+1);
            [a,l,3.*d-2.*l-r,l+r-2.*d]
        };
        result.push((times[i]/total,times[i+1]/total,axis(0),axis(1)));
    }
    Ok(PanPlan { legs: result, seconds: 0., travel_seconds: 0., anchors: Vec::new() })
}
