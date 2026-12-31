//! CC-49 · Build the reference workspace and adaptive layouts
//! Assignment: planning/tickets/CC-49.md
//! Prerequisites: CC-48

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-49 · Build the reference workspace and adaptive layouts
///
/// The viewer, tools and timeline must retain the source proportions when resized or moved between monitors.
///
/// Users can resize the workspace, reopen their layout and recover panels after disconnecting a screen.
///
/// # Implementation checklist
/// - [ ] `CC-49.01` At 1440×900 lay out 52/188/836/244 px columns with 14 px gaps, 16 px margins and 284 px timeline.
/// - [ ] `CC-49.02` At 1920×1080 lay out 60/230/1206/290 px columns with 16 px gaps, 20 px margins and 365 px timeline.
/// - [ ] `CC-49.03` Match header, workspace, status and inset heights in the design spec.
/// - [ ] `CC-49.04` Support a movable divider and virtual scrolling.
/// - [ ] `CC-49.05` Adapt the 1024 px layout and provide drawers for short windows and 200% scale.
/// - [ ] `CC-49.06` Save custom workspace positions independently of project content and recover inaccessible windows.
///
/// # Required behavior and failure handling
/// Resize during a selection and unplug the secondary monitor. Verify reachable scope, viewer and timeline with unchanged selection, object coordinates and undo history.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
///
/// Bounds and the requested top of the timeline are in window coordinates.
/// The design grid is logical. A collapsed pane has no docked rectangle.
/// Never write the clamped divider back into the user's saved preference.
pub fn arrange_workspace(
    ctx: &TaskContext,
    window: Rect,
    scale: f32,
    divider_y: Option<f32>,
) -> Result<WorkspaceLayout, Failure> {
    if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-49"));
    }
    let invalid = Failure::Invalid("CC-49");
    if ![window.width, window.height, scale]
        .iter()
        .all(|n| n.is_finite() && *n > 0.)
        || !window.origin.x.is_finite()
        || !window.origin.y.is_finite()
        || !(window.origin.x + window.width).is_finite()
        || !(window.origin.y + window.height).is_finite()
        || divider_y.is_some_and(|y| !y.is_finite())
    {
        return Err(invalid);
    }
    let width = window.width / scale;
    let height = window.height / scale;
    if !width.is_finite() || !height.is_finite() || width <= 0. || height <= 0. {
        return Err(invalid);
    }

    // CC-49.01–03. The reference editor starts below the menu. Scale the
    // frame on its shorter axis, then divide the inner workspace by share.
    let menu = 32_f32.min(height / 4.);
    let short = width.min(height - menu);
    let inset = ((short * 0.016).clamp(4., 21.) + (short * 0.018).clamp(5., 23.))
        .min(short / 12.);
    let content = width - inset * 2.;
    let available = height - menu - inset * 2.;
    let gap = (content * 0.01).clamp(6., 18.).min(content / 12.);
    let row_gap = (available * 0.016).clamp(6., 17.).min(available / 16.);
    let header = (available * 0.082).clamp(46., 76.).min(available / 5.);
    let top = menu + inset + header + row_gap;
    let room = available - header - row_gap * 2.;

    // CC-49.04–06. Clamp a divider restored from another screen while
    // keeping both the preview and timeline accessible on short windows.
    // The timeline includes its status row. Reserve its share before the viewer.
    let target = room - available * 0.351;
    let min_view = 244_f32.min(room * 0.5);
    let min_timeline = 180_f32.min(room * 0.4);
    let view_h = divider_y
        .map(|y| (y - window.origin.y) / scale - row_gap - top)
        // A stale pixel position can collapse either pane after a scale
        // change. Restore the reference split without overwriting the profile.
        .filter(|&y| y >= min_view - 0.5 && y <= room - min_timeline + 0.5)
        .unwrap_or(target)
        .clamp(min_view, room - min_timeline);
    let timeline_h = room - view_h;
    let rail = (content * 0.041).clamp(52., 72.).min(content / 4.);
    // CC-49. A short host cannot fit both docked bodies. Keep the
    // timeline reachable in the scrolling workspace and open side drawers.
    let dock = room >= 244. + 180. && height >= 600.;
    let assets = (dock && width >= 650.).then(|| (content * 0.147).clamp(182., 290.));
    let inspector = (dock && width >= 900.).then(|| (content * 0.188).clamp(224., 346.));
    let left = inset + rail + gap;
    let viewer_x = left + assets.map_or(0., |w| w + gap);
    let viewer_end = width - inset - inspector.map_or(0., |w| w + gap);
    let rect = |x: f32, y: f32, w: f32, h: f32| Rect {
        origin: Point {
            x: window.origin.x + x * scale,
            y: window.origin.y + y * scale,
        },
        width: w * scale,
        height: h * scale,
    };
    let layout = WorkspaceLayout {
        header: rect(inset, menu + inset, content, header),
        rail: rect(inset, top, rail, view_h),
        assets: assets.map(|w| rect(left, top, w, view_h)),
        viewer: rect(viewer_x, top, viewer_end - viewer_x, view_h),
        inspector: inspector.map(|w| rect(width - inset - w, top, w, view_h)),
        timeline: rect(inset, top + view_h + row_gap, content, timeline_h),
    };
    for bounds in [
        Some(&layout.header),
        Some(&layout.rail),
        layout.assets.as_ref(),
        Some(&layout.viewer),
        layout.inspector.as_ref(),
        Some(&layout.timeline),
    ]
    .into_iter()
    .flatten()
    {
        if !bounds.origin.x.is_finite()
            || !bounds.origin.y.is_finite()
            || !bounds.width.is_finite()
            || !bounds.height.is_finite()
            || bounds.width <= 0.
            || bounds.height <= 0.
        {
            return Err(invalid);
        }
    }
    Ok(layout)
}
