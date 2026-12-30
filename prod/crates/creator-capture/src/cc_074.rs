//! CC-74 · Record consent-scoped pointer metadata and fallback capabilities
//! Assignment: planning/tickets/CC-74.md
//! Prerequisites: CC-67, CC-68, CC-70, CC-72

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-74 · Record consent-scoped pointer metadata and fallback capabilities
///
/// Collect cursor positions, shapes, hotspots and available clicks independently from video for downstream pointer effects.
///
/// Each take accurately states whether the cursor is replaceable and which emphasis events are available.
///
/// # Implementation checklist
/// - [ ] `CC-74.01` Timestamp positions, visibility, shape, hotspot and permitted buttons using the take geometry and clock.
/// - [ ] `CC-74.02` Use Wayland metadata mode 4 when offered, otherwise embedded 2 or supported hidden 1 with a working alternative.
/// - [ ] `CC-74.03` Use XFixes and permitted XInput2 on X11.
/// - [ ] `CC-74.04` Limit Windows input to the granted region and current interval.
/// - [ ] `CC-74.05` Use a permitted mouse-only source on macOS and release it at Stop.
/// - [ ] `CC-74.06` Expose dwell and manual focus markers when click telemetry is absent.
/// - [ ] `CC-74.07` Never collect unrestricted raw input or redraw over a baked arrow.
///
/// # Required behavior and failure handling
/// Move and crop a window on mixed-DPI monitors, deny click permission and record with embedded cursor. Check no events outside the take, no fabricated clicks and exactly one arrow.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn collect_pointer_samples(
    ctx: &TaskContext,
    grant: &CaptureGrant,
    geometry: Rect,
    packets: &[CapturePacket],
) -> Result<Vec<PointerSample>, Failure> {
    // One granted picture source per batch. Device adapters must strip
    // unapproved button data before handing off pointer packets.
    let bad = Failure::Invalid("CC-74");
    let check = || {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(Failure::Cancelled("CC-74"));
        }
        if grant.scope_id.trim().is_empty()
            || grant.expiry.is_some_and(|end| SystemTime::now() >= end)
            || !matches!(&grant.source,DeviceChoice::Display(id)|DeviceChoice::Window(id) if !id.trim().is_empty())
        {
            return Err(Failure::Unavailable("CC-74"));
        }
        Ok(())
    };
    check()?;
    let valid = |r: &Rect| {
        r.width > 0.
            && r.height > 0.
            && [r.width, r.height, r.origin.x, r.origin.y]
                .into_iter()
                .all(f32::is_finite)
    };
    if !valid(&geometry) {
        return Err(bad);
    }
    let mut area = &geometry;
    let mut last: Option<(u32, Timestamp)> = None;
    let mut samples = Vec::new();
    for packet in packets {
        check()?;
        if !matches!(
            &packet.media,
            PacketData::Geometry(_) | PacketData::Pointer(_)
        ) {
            continue;
        }
        if let Some((id, at)) = last
            && (packet.stream != id || packet.pts.rate != at.rate || packet.pts.ticks < at.ticks)
        {
            return Err(bad);
        }
        last = Some((packet.stream, packet.pts));
        match &packet.media {
            PacketData::Geometry(r) if valid(r) => area = r,
            PacketData::Pointer(p) => {
                if p.at != packet.pts
                    || p.shape.trim().is_empty()
                    || p.shape.len() > 256
                    || p.shape.chars().any(char::is_control)
                    || p.scale <= 0.
                    || ![p.scale, p.tip.x, p.tip.y, p.hotspot.x, p.hotspot.y]
                        .into_iter()
                        .all(f32::is_finite)
                {
                    return Err(bad);
                }
                let x = p.tip.x - area.origin.x;
                let y = p.tip.y - area.origin.y;
                if p.shape == "embedded" {
                    return Err(Failure::Unavailable("CC-74"));
                }
                if p.shape == "hidden"
                    || !(0.0..area.width).contains(&x)
                    || !(0.0..area.height).contains(&y)
                {
                    // Do not retain a coordinate or button from outside the grant.
                    samples.push(PointerSample {
                        at: p.at,
                        tip: Point { x: 0., y: 0. },
                        hotspot: Point { x: 0., y: 0. },
                        shape: "hidden".into(),
                        scale: 1.,
                        click: None,
                    });
                } else {
                    samples.push(PointerSample {
                        at: p.at,
                        tip: Point { x, y },
                        hotspot: p.hotspot.clone(),
                        shape: p.shape.clone(),
                        scale: p.scale,
                        click: p.click,
                    });
                }
            }
            _ => return Err(bad),
        }
    }
    check()?;
    Ok(samples)
}
