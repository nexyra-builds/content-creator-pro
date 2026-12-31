//! CC-93 · Add live Ken Burns pan and pointer-follow modes
//! Assignment: planning/tickets/CC-93.md
//! Prerequisites: CC-90, CC-92

use creator_contracts::{Failure, TaskContext, domain::*};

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
) -> Result<Vec<(f64, f64, [f64;4], [f64;4])>, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-93"));
    }
    if !(1..=64).contains(&camera.points.len()) || !aspect.is_finite() || aspect<=0. {
        return Err(Failure::Invalid("Choose a camera target."));
    }
    let mut points:Vec<_>=camera.points.iter().map(|p|p.map(|x|f64::from(x)/10000.)).collect();
    points.dedup();
    if points.len()==1 {
        let [x,y]=points[0];
        return Ok(vec![(0.,1.,[x,0.,0.,0.],[y,0.,0.,0.])]);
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
    Ok(result)
}
