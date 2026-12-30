//! CC-78 · Record live picture-in-picture while retaining independent originals
//! Assignment: planning/tickets/CC-78.md
//! Prerequisites: CC-39, CC-41, CC-64, CC-66, CC-69, CC-71, CC-73, CC-77

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-78 · Record live picture-in-picture while retaining independent originals
///
/// Compose the optional webcam into the live preview and saved playback take while preserving a clean screen and synchronized editable camera.
///
/// Stop yields a playable inset recording immediately and later edits can remove or reposition the camera without a second copy.
///
/// # Implementation checklist
/// - [ ] `CC-78.01` Use the chosen live layout for both preview and composed take.
/// - [ ] `CC-78.02` Keep independent clean streams and prefer them in the editor layer stack.
/// - [ ] `CC-78.03` Exclude the camera preview from captured content or move or hide it with an explanation.
/// - [ ] `CC-78.04` Permit screen continuation with a marked gap on webcam loss.
/// - [ ] `CC-78.05` Maintain separate audio levels through pauses and edits.
/// - [ ] `CC-78.06` Retain an editable camera layout through reopen and export.
/// - [ ] `CC-78.07` Ensure disabled mode never opens the camera.
///
/// # Required behavior and failure handling
/// Record with PiP, inspect the raw screen, raw camera and composed file, then hide and reposition the camera after reopening. Test webcam removal and disabled mode with zero camera opens.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-78.01–03. A live take has no sealed manifest yet. Use the worker's
/// current packed pictures, never reopen a device. The clean frame goes to
/// its own encoder before this copy is composited. Recycle the output.
pub fn compose_live_camera_preview(
    ctx: &TaskContext,
    screen: &VideoFrame,
    camera: &VideoFrame,
    corner: creator_ipc::capture::Corner,
    mut pixels: Vec<u8>,
) -> Result<VideoFrame, Failure> {
    use creator_ipc::capture::Corner::*;
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-78"));
    }
    for image in [screen, camera] {
        let [w, h] = image.size;
        if w == 0
            || h == 0
            || w > 16384
            || h > 16384
            || image.stride < w as usize * 4
            || image.stride.checked_mul(h as usize) != Some(image.pixels.len())
            || !matches!(image.format.as_str(), "bgra8" | "rgba8")
        {
            return Err(Failure::Invalid("CC-78"));
        }
    }
    let [w, h] = screen.size.map(|v| v as usize);
    let [cw, ch] = camera.size.map(|v| v as usize);
    let scale = (w as f64 / (4. * cw as f64)).min(h as f64 / (3. * ch as f64));
    let width = (cw as f64 * scale).round().max(1.) as usize;
    let height = (ch as f64 * scale).round().max(1.) as usize;
    let margin = w.min(h) / 36;
    let x = if matches!(corner, TopLeft | BottomLeft) {
        margin
    } else {
        w - width - margin
    };
    let y = if matches!(corner, TopLeft | TopRight) {
        margin
    } else {
        h - height - margin
    };
    pixels.clear();
    // Native capture surfaces may have row padding. Keep padding out of
    // the packed encoder pipe and leave the clean frame unchanged.
    let stride = w * 4;
    pixels.try_reserve_exact(stride * h).map_err(|_| Failure::Unavailable("CC-78"))?;
    if screen.stride == stride {
        pixels.extend_from_slice(&screen.pixels);
    } else {
        for row in screen.pixels.chunks_exact(screen.stride) {
            pixels.extend_from_slice(&row[..stride]);
        }
    }
    let swap = screen.format != camera.format;
    // Align pixel centers in both axes. Use the same uniform fit above for
    // every camera shape and blend adjacent pixels instead of snapping fine
    // hair, text and logo edges to the nearest input pixel.
    let sample = |index: usize, source: usize, target: usize| {
        let pos = (((2 * index + 1) * source * 128) / target)
            .saturating_sub(128)
            .min((source - 1) * 256);
        let left = pos / 256;
        (left, (left + 1).min(source - 1), (pos % 256) as u32)
    };
    for row in 0..height {
        if ctx.cancelled.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled("CC-78"));
        }
        let (top, bottom, wy) = sample(row, ch, height);
        let upper = &camera.pixels[top * camera.stride..][..camera.stride];
        let lower = &camera.pixels[bottom * camera.stride..][..camera.stride];
        let offset = (y + row) * stride + x * 4;
        for (col, target) in pixels[offset..offset + width * 4]
            .chunks_exact_mut(4)
            .enumerate()
        {
            let (left, right, wx) = sample(col, cw, width);
            for (channel, out) in target[..3].iter_mut().enumerate() {
                let a = left * 4 + channel;
                let b = right * 4 + channel;
                let top = u32::from(upper[a]) * (256 - wx) + u32::from(upper[b]) * wx;
                let bottom = u32::from(lower[a]) * (256 - wx) + u32::from(lower[b]) * wx;
                *out = ((top * (256 - wy) + bottom * wy + 32_768) >> 16) as u8;
            }
            if swap {
                target.swap(0, 2);
            }
            target[3] = 255;
        }
    }
    Ok(VideoFrame {
        pixels,
        size: screen.size,
        stride,
        pts: screen.pts,
        format: screen.format.clone(),
        color_space: screen.color_space.clone(),
    })
}
