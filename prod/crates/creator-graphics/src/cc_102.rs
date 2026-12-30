//! CC-102 · Preserve independent aspect-ratio variants
//! Assignment: planning/tickets/CC-102.md
//! Prerequisites: CC-101

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-102 · Preserve independent aspect-ratio variants
///
/// One landscape recording needs multiple destination-specific layouts without overwriting earlier choices.
///
/// The user switches between source, landscape, portrait and square layouts with editable framing per version.
///
/// # Implementation checklist
/// - [x] `CC-102.01` Support source, 16:9, 9:16, 1:1, 4:5, 4:3 and supported custom shapes.
/// - [x] `CC-102.02` Duplicate a layout without duplicating source footage.
/// - [x] `CC-102.03` Retain each variant's crop, framing, camera, graphics and caption positions.
/// - [x] `CC-102.04` Recompute safe areas and offer reversible reflow while preserving manual pins.
/// - [x] `CC-102.05` Keep proxy quality and viewport size independent of final dimensions.
///
/// # Required behavior and failure handling
/// Create portrait and square copies, change a crop in one and reopen all versions. Confirm the original is intact and ambiguous cropping prompts review.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn derive_aspect_variant(
    ctx: &TaskContext,
    current: &CompositionLayout,
    size: [u32; 2],
    reflow: bool,
) -> Result<CompositionLayout, Failure> {
    if size.iter().any(|n| !(16..=8192).contains(n) || n % 2 != 0) {
        return Err(Failure::Invalid(
            "Choose even dimensions from 16 through 8192.",
        ));
    }
    let mut copy = current.clone();
    if copy.size != size {copy.delivery=None;}
    copy.size = size;
    if !reflow {
        return Ok(copy);
    }
    let aspect = size[0] as f32 / size[1] as f32;
    let old = current.size[0] as f32 / current.size[1].max(1) as f32;
    let safe = if aspect < 1. { 0.1 } else { 0.05 };
    let protected = copy.focus.values().map(|v| v.2).collect::<Vec<_>>();
    if copy.caption == [0; 2] {
        copy.caption = if protected.iter().any(|r| r[3] > 7500) {
            [50, 14]
        } else {
            [50, 86]
        };
    }
    for item in copy.poses.values_mut() {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-102"));
        }
        if item.locked || item.pinned || item.recording.is_some() {
            continue;
        }
        let [x, y, w, h] = item.rect;
        let target = h * aspect / old;
        let k = 1_f32.min((1. - 2. * safe) / w.max(target));
        let (nw, nh) = (w * k, target * k);
        let nx = (x + (w - nw) / 2.).clamp(safe, (1. - safe - nw).max(safe));
        let mut ny = (y + (h - nh) / 2.).clamp(safe, (1. - safe - nh).max(safe));
        let blocked = |top: f32| {
            protected.iter().any(|&[l, t, r, b]| {
                nx < r as f32 / 10000.
                    && nx + nw > l as f32 / 10000.
                    && top < b as f32 / 10000.
                    && top + nh > t as f32 / 10000.
            })
        };
        if blocked(ny) {
            for candidate in [safe, 1. - safe - nh] {
                if !blocked(candidate) {
                    ny = candidate;
                    break;
                }
            }
        }
        item.rect = [nx, ny, nw, nh];
    }
    Ok(copy)
}
