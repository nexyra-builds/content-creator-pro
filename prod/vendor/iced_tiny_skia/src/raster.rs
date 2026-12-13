use crate::core::image as raster;
use crate::core::{Rectangle, Size};
use crate::graphics;

use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;
use std::collections::hash_map;

#[derive(Debug)]
pub struct Pipeline {
    cache: RefCell<Cache>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            cache: RefCell::new(Cache::default()),
        }
    }

    pub fn dimensions(&self, handle: &raster::Handle) -> Size<u32> {
        if let Some((image, _)) = self.cache.borrow_mut().allocate(handle) {
            Size::new(image.width(), image.height())
        } else {
            Size::new(0, 0)
        }
    }

    pub fn draw(
        &mut self,
        handle: &raster::Handle,
        filter_method: raster::FilterMethod,
        bounds: Rectangle,
        opacity: f32,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        transform: tiny_skia::Transform,
        clip_mask: Option<&tiny_skia::Mask>,
        clip_bounds: Rectangle,
    ) {
        if let Some((image, opaque)) = self.cache.borrow_mut().allocate(handle) {
            let width_scale = bounds.width / image.width() as f32;
            let height_scale = bounds.height / image.height() as f32;

            let transform = transform.pre_scale(width_scale, height_scale);

            let quality = match filter_method {
                raster::FilterMethod::Linear => {
                    tiny_skia::FilterQuality::Bilinear
                }
                raster::FilterMethod::Nearest => {
                    tiny_skia::FilterQuality::Nearest
                }
            };

            let x = (bounds.x / width_scale) as i32;
            let y = (bounds.y / height_scale) as i32;
            // CC-47 / CC-49 / CC-59. A mask does not bound tiny-skia's
            // image sampling work. Modal typing and focus changes must not
            // resample the entire fullscreen blur for a small dirty region.
            // Keep the original source origin, filtering and opacity, and
            // clip only the axis-aligned paint geometry in physical pixels.
            // The existing mask still owns exact fractional clip coverage.
            if !transform.has_skew()
                && transform.sx > 0.0
                && transform.sy > 0.0
                && transform.is_finite()
            {
                let pattern = transform.pre_translate(x as f32, y as f32);
                // CC-49 / CC-58 / CC-59. The modal worker prepares opaque
                // native-size backdrops. Avoid the generic floating-point
                // gather sampler for these aligned rows; retain it for every
                // scaled, rotated, translucent or partially masked image.
                if opaque && quality == tiny_skia::FilterQuality::Nearest
                    && pattern.tx.abs() < i32::MAX as f32
                    && pattern.ty.abs() < i32::MAX as f32
                    && clip_mask.is_some()
                    && opacity.is_finite() && (0.0..=1.0).contains(&opacity)
                {
                    let ox = pattern.tx.round() as i64;
                    let oy = pattern.ty.round() as i64;
                    let left = (clip_bounds.x.floor() as i64).max(0).max(ox);
                    let top = (clip_bounds.y.floor() as i64).max(0).max(oy);
                    let right = ((clip_bounds.x + clip_bounds.width).ceil() as i64)
                        .min(i64::from(pixels.width())).min(ox + i64::from(image.width()));
                    let bottom = ((clip_bounds.y + clip_bounds.height).ceil() as i64)
                        .min(i64::from(pixels.height())).min(oy + i64::from(image.height()));
                    if right > left && bottom > top {
                        let (left, top, right, bottom) =
                            (left as usize, top as usize, right as usize, bottom as usize);
                        let stride = pixels.width() as usize;
                        // Fractional display zoom can place a native-size image
                        // between pixel boundaries. Qualify actual nearest
                        // sample indices at both endpoints; the phase is linear,
                        // so all intermediate pixels then select the same texels.
                        // The margin excludes floating-point boundary ambiguity.
                        let same_samples = |start: usize, end: usize, origin: i64,
                                            scale: f32, offset: f32| {
                            [start, end - 1].into_iter().all(|p| {
                                let phase = (p as f32 + 0.5 - offset) / scale
                                    - (p as i64 - origin) as f32;
                                (0.01..0.99).contains(&phase)
                            })
                        };
                        let covered = same_samples(left, right, ox, pattern.sx, pattern.tx)
                            && same_samples(top, bottom, oy, pattern.sy, pattern.ty)
                            // The transformed outer edges must cover exactly
                            // these native pixel centers too; do not truncate
                            // a genuinely enlarged image to its source size.
                            && (pattern.tx - ox as f32).abs() < 0.49
                            && (pattern.ty - oy as f32).abs() < 0.49
                            && (pattern.tx + image.width() as f32 * pattern.sx
                                - (ox + i64::from(image.width())) as f32).abs() < 0.49
                            && (pattern.ty + image.height() as f32 * pattern.sy
                                - (oy + i64::from(image.height())) as f32).abs() < 0.49
                            && clip_mask.is_none_or(|mask| (top..bottom).all(|row|
                            mask.data()[row * stride + left..row * stride + right]
                                .iter().all(|coverage| *coverage == 255)));
                        if covered {
                            let source_stride = image.width() as usize;
                            let width = (right - left) * 4;
                            for row in top..bottom {
                                let src = (((row as i64 - oy) as usize) * source_stride
                                    + (left as i64 - ox) as usize) * 4;
                                let dst = (row * stride + left) * 4;
                                let source = &image.data()[src..src + width];
                                let target = &mut pixels.data_mut()[dst..dst + width];
                                if opacity == 1.0 {
                                    target.copy_from_slice(source);
                                } else if opacity != 0.0 {
                                    // Both images are premultiplied. Opaque source
                                    // makes source-over a vectorizable interpolation.
                                    for (dest, source) in target.iter_mut().zip(source) {
                                        *dest = (f32::from(*source) * opacity
                                            + f32::from(*dest) * (1.0 - opacity) + 0.5) as u8;
                                    }
                                }
                            }
                            return;
                        }
                    }
                }
                let physical = Rectangle {
                    x: pattern.tx,
                    y: pattern.ty,
                    width: image.width() as f32 * pattern.sx,
                    height: image.height() as f32 * pattern.sy,
                };
                let Some(clipped) =
                    physical.intersection(&clip_bounds.expand(1.0))
                else {
                    return;
                };
                let Some(rect) = tiny_skia::Rect::from_xywh(
                    clipped.x,
                    clipped.y,
                    clipped.width,
                    clipped.height,
                ) else {
                    return;
                };
                pixels.fill_rect(
                    rect,
                    &tiny_skia::Paint {
                        shader: tiny_skia::Pattern::new(
                            image,
                            tiny_skia::SpreadMode::Pad,
                            quality,
                            opacity,
                            pattern,
                        ),
                        anti_alias: false,
                        ..Default::default()
                    },
                    tiny_skia::Transform::identity(),
                    clip_mask,
                );
                return;
            }

            pixels.draw_pixmap(
                x,
                y,
                image,
                &tiny_skia::PixmapPaint {
                    quality,
                    opacity,
                    ..Default::default()
                },
                transform,
                clip_mask,
            );
        }
    }

    pub fn trim_cache(&mut self) {
        self.cache.borrow_mut().trim();
    }
}

#[derive(Debug, Default)]
struct Cache {
    entries: FxHashMap<raster::Id, Option<Entry>>,
    hits: FxHashSet<raster::Id>,
}

impl Cache {
    pub fn allocate(
        &mut self,
        handle: &raster::Handle,
    ) -> Option<(tiny_skia::PixmapRef<'_>, bool)> {
        let id = handle.id();

        if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
            let image = graphics::image::load(handle).ok()?;

            let mut buffer =
                vec![0u32; image.width() as usize * image.height() as usize];

            let mut opaque = true;
            for (i, pixel) in image.pixels().enumerate() {
                let [r, g, b, a] = pixel.0;
                opaque &= a == 255;

                buffer[i] = bytemuck::cast(
                    tiny_skia::ColorU8::from_rgba(b, g, r, a).premultiply(),
                );
            }

            let _ = entry.insert(Some(Entry {
                width: image.width(),
                height: image.height(),
                pixels: buffer,
                opaque,
            }));
        }

        let _ = self.hits.insert(id);
        self.entries.get(&id).unwrap().as_ref().map(|entry| {
            (tiny_skia::PixmapRef::from_bytes(
                bytemuck::cast_slice(&entry.pixels),
                entry.width,
                entry.height,
            )
            .expect("Build pixmap from image bytes"), entry.opaque)
        })
    }

    fn trim(&mut self) {
        self.entries.retain(|key, _| self.hits.contains(key));
        self.hits.clear();
    }
}

#[derive(Debug)]
struct Entry {
    opaque: bool,
    width: u32,
    height: u32,
    pixels: Vec<u32>,
}
