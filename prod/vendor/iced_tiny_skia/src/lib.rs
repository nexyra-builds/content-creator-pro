#![allow(missing_docs)]
#![cfg_attr(docsrs, feature(doc_auto_cfg))]
pub mod window;

mod engine;
mod layer;
mod primitive;
mod settings;
mod text;

#[cfg(feature = "image")]
mod raster;

#[cfg(feature = "svg")]
mod vector;

#[cfg(feature = "geometry")]
pub mod geometry;

pub use iced_graphics as graphics;
pub use iced_graphics::core;

pub use layer::Layer;
pub use primitive::Primitive;
pub use settings::Settings;

#[cfg(feature = "geometry")]
pub use geometry::Geometry;

use crate::core::renderer;
use crate::core::{
    Background, Color, Font, Pixels, Point, Rectangle, Transformation,
};
use crate::engine::Engine;
use crate::graphics::compositor;
use crate::graphics::text::{Editor, Paragraph};
use crate::graphics::Viewport;

/// A [`tiny-skia`] graphics renderer for [`iced`].
///
/// [`tiny-skia`]: https://github.com/RazrFalcon/tiny-skia
/// [`iced`]: https://github.com/iced-rs/iced
#[derive(Debug)]
pub struct Renderer {
    default_font: Font,
    default_text_size: Pixels,
    layers: layer::Stack,
    engine: Engine, // TODO: Shared engine
}

impl Renderer {
    pub fn new(default_font: Font, default_text_size: Pixels) -> Self {
        Self {
            default_font,
            default_text_size,
            layers: layer::Stack::new(),
            engine: Engine::new(),
        }
    }

    pub fn layers(&mut self) -> &[Layer] {
        self.layers.flush();
        self.layers.as_slice()
    }

    pub fn draw<T: AsRef<str>>(
        &mut self,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        clip_mask: &mut tiny_skia::Mask,
        viewport: &Viewport,
        damage: &[Rectangle],
        background_color: Color,
        overlay: &[T],
    ) {
        let physical_size = viewport.physical_size();
        let scale_factor = viewport.scale_factor() as f32;

        if !overlay.is_empty() {
            let path = tiny_skia::PathBuilder::from_rect(
                tiny_skia::Rect::from_xywh(
                    0.0,
                    0.0,
                    physical_size.width as f32,
                    physical_size.height as f32,
                )
                .expect("Create damage rectangle"),
            );

            pixels.fill_path(
                &path,
                &tiny_skia::Paint {
                    shader: tiny_skia::Shader::SolidColor(engine::into_color(
                        Color {
                            a: 0.1,
                            ..background_color
                        },
                    )),
                    anti_alias: false,
                    ..Default::default()
                },
                tiny_skia::FillRule::default(),
                tiny_skia::Transform::identity(),
                None,
            );
        }

        self.layers.flush();

        // Several nested layers share the same physical clip on a small
        // update. Reuse it instead of clearing a window-sized mask per layer.
        let mut mask_bounds = None;
        let mut set_clip = |mask: &mut tiny_skia::Mask, bounds| {
            if mask_bounds != Some(bounds) {
                engine::adjust_clip_mask(mask, mask_bounds, bounds);
                mask_bounds = Some(bounds);
            }
        };
        for &region in damage {
            let region = region * scale_factor;

            let path = tiny_skia::PathBuilder::from_rect(
                tiny_skia::Rect::from_xywh(
                    region.x,
                    region.y,
                    region.width,
                    region.height,
                )
                .expect("Create damage rectangle"),
            );

            let stride = pixels.width() as usize;
            let x0 = (region.x.round() as usize).min(stride);
            let x1 = ((region.x + region.width).round() as usize).min(stride);
            let y0 = (region.y.round() as usize).min(pixels.height() as usize);
            let y1 = ((region.y + region.height).round() as usize).min(pixels.height() as usize);
            let clear = engine::into_color(background_color).to_color_u8().premultiply();
            for row in y0..y1 {
                pixels.pixels_mut()[row * stride + x0..row * stride + x1].fill(clear);
            }

            for (index, layer) in self.layers.iter().enumerate() {
                let Some(clip_bounds) =
                    region.intersection(&(layer.bounds * scale_factor))
                else {
                    continue;
                };

                set_clip(clip_mask, clip_bounds);

                // CC-47.02 / CC-49. The software viewer moves over static
                // panels. Reuse only the bottom layer's painted quads, never
                // text, SVGs, media, canvas primitives or a window snapshot.
                // Match every intersecting quad in paint order, including
                // scale and physical clip. A moving thumb is still live.
                let physical = Transformation::scale(scale_factor);
                let paint =
                    |engine: &mut Engine,
                     pix: &mut tiny_skia::PixmapMut<'_>,
                     mask: &mut tiny_skia::Mask,
                     items: &[(renderer::Quad, Background)]| {
                        for (quad, background) in items {
                            engine.draw_quad(
                                quad,
                                background,
                                physical,
                                pix,
                                mask,
                                clip_bounds,
                            );
                        }
                    };
                let mut skip = 0;
                if index == 0
                    && overlay.is_empty()
                    && region.is_within(&(layer.bounds * scale_factor))
                    && background_color.a == 1.0
                    && region.width * region.height >= 1024.0
                    && region.width >= 4.0
                    && region.height >= 4.0
                    && region.width * region.height <= 4194304.0
                    && pixels.width() == physical_size.width
                    && pixels.height() == physical_size.height
                    && clip_mask.width() == physical_size.width
                    && clip_mask.height() == physical_size.height
                {
                    let region = clip_bounds;
                    let mut panels = Vec::new();
                    let mut count = 0;
                    for (i, item) in layer.quads.iter().enumerate() {
                        let rect = item.0.bounds * physical;
                        if !rect.intersects(&region) {
                            continue;
                        }
                        if item.0.shadow.color.a != 0.0 || panels.len() >= 128 {
                            break;
                        }
                        panels.push(*item);
                        if rect.area() >= 65536.0 {
                            count = panels.len();
                            skip = i + 1;
                        }
                    }
                    panels.truncate(count);
                    if count != 0 {
                        // Non-antialiased rectangular masks supply the exact
                        // integer span. Never copy a fractional neighbour.
                        let stride = pixels.width() as usize;
                        let height = pixels.height() as usize;
                        let x = (region.x.floor() as usize).min(stride);
                        let y = (region.y.floor() as usize).min(height);
                        let right =
                            ((region.x + region.width).ceil() as usize).min(stride);
                        let bottom =
                            ((region.y + region.height).ceil() as usize).min(height);
                        let mask = clip_mask.data();
                        let mid_y = (y + bottom) / 2;
                        let mid_x = (x + right) / 2;
                        let inside = |u: usize, v: usize| mask[v * stride + u] == 255;
                        if x + 2 < right && y + 2 < bottom && inside(mid_x, mid_y) {
                            let x = x + usize::from(!inside(x, mid_y));
                            let y = y + usize::from(!inside(mid_x, y));
                            let right = right - usize::from(!inside(right - 1, mid_y));
                            let bottom =
                                bottom - usize::from(!inside(mid_x, bottom - 1));
                            let width = (right - x) * 4;
                            let bytes = width * (bottom - y);
                            let key = (
                                physical_size,
                                scale_factor,
                                (x, y, right, bottom),
                                background_color,
                                panels,
                            );
                            type Key = (
                                core::Size<u32>,
                                f32,
                                (usize, usize, usize, usize),
                                Color,
                                Vec<(renderer::Quad, Background)>,
                            );
                            // CC-45.01. Bound all retained spans on a drawing
                            // thread by byte cost, including secondary windows.
                            thread_local! {
                                static SPANS: std::cell::RefCell<std::collections::VecDeque<(Key, Vec<u8>)>> =
                                    const { std::cell::RefCell::new(std::collections::VecDeque::new()) };
                            }
                            SPANS.with(|cell| {
                                let mut cache = cell.borrow_mut();
                                let row = |v: usize| {
                                    let start = (v * stride + x) * 4;
                                    start..start + width
                                };
                                if let Some(i) =
                                    cache.iter().position(|(p, _)| p == &key)
                                {
                                    let hit = cache.remove(i).unwrap();
                                    for (v, data) in
                                        (y..bottom).zip(hit.1.chunks_exact(width))
                                    {
                                        pixels.data_mut()[row(v)].copy_from_slice(data);
                                    }
                                    cache.push_front(hit);
                                } else {
                                    paint(&mut self.engine, pixels, clip_mask, &key.4);
                                    const MAX: usize = 24 * 1024 * 1024;
                                    while cache.len() >= 12
                                        || cache
                                            .iter()
                                            .map(|(_, v)| v.capacity())
                                            .sum::<usize>()
                                            + bytes
                                            > MAX
                                    {
                                        if cache.pop_back().is_none() {
                                            return;
                                        }
                                    }
                                    let mut saved = Vec::with_capacity(bytes);
                                    for v in y..bottom {
                                        saved.extend_from_slice(
                                            &pixels.data_mut()[row(v)],
                                        );
                                    }
                                    cache.push_front((key, saved));
                                }
                            });
                        } else {
                            skip = 0;
                        }
                    }
                }
                paint(&mut self.engine, pixels, clip_mask, &layer.quads[skip..]);

                for group in &layer.primitives {
                    // CC-49. Canvas coordinates and its origin are logical.
                    // Move to the widget origin before converting to pixels.
                    let physical = Transformation::scale(scale_factor)
                        * group.transformation();
                    let Some(new_clip_bounds) =
                        (group.clip_bounds() * physical).intersection(&clip_bounds)
                    else {
                        continue;
                    };

                    set_clip(clip_mask, new_clip_bounds);

                    for primitive in group.as_slice() {
                        self.engine.draw_primitive(
                            primitive,
                            physical,
                            pixels,
                            clip_mask,
                            new_clip_bounds,
                        );
                    }

                    set_clip(clip_mask, clip_bounds);
                }

                for image in &layer.images {
                    self.engine.draw_image(
                        image,
                        Transformation::scale(scale_factor),
                        pixels,
                        clip_mask,
                        clip_bounds,
                    );
                }

                for group in &layer.text {
                    let physical =
                        Transformation::scale(scale_factor) * group.transformation();
                    for text in group.as_slice() {
                        // CC-49 / CC-58. Honor the text viewport as well as
                        // damage and layer clips, including nested scrolling.
                        let text_clip = match text {
                            graphics::Text::Paragraph { clip_bounds, transformation, .. }
                            | graphics::Text::Editor { clip_bounds, transformation, .. } => {
                                *clip_bounds * (physical * *transformation)
                            }
                            graphics::Text::Cached { clip_bounds, .. } => *clip_bounds * physical,
                            graphics::Text::Raw { raw, transformation } => {
                                raw.clip_bounds * (physical * *transformation)
                            }
                        };
                        let Some(text_clip) = text_clip.intersection(&clip_bounds) else {
                            continue;
                        };
                        let text_clip = match group {
                            layer::Item::Live(_) => text_clip,
                            _ => {
                                let Some(clip) = text_clip.intersection(&(group.clip_bounds() * physical))
                                else { continue; };
                                clip
                            }
                        };
                        set_clip(clip_mask, text_clip);
                        self.engine.draw_text(
                            text,
                            physical,
                            pixels,
                            clip_mask,
                            text_clip,
                        );
                    }
                }
            }

            if !overlay.is_empty() {
                pixels.stroke_path(
                    &path,
                    &tiny_skia::Paint {
                        shader: tiny_skia::Shader::SolidColor(
                            engine::into_color(Color::from_rgb(1.0, 0.0, 0.0)),
                        ),
                        anti_alias: false,
                        ..tiny_skia::Paint::default()
                    },
                    &tiny_skia::Stroke {
                        width: 1.0,
                        ..tiny_skia::Stroke::default()
                    },
                    tiny_skia::Transform::identity(),
                    None,
                );
            }
        }

        self.engine.trim();
    }
}

impl core::Renderer for Renderer {
    fn start_layer(&mut self, bounds: Rectangle) {
        self.layers.push_clip(bounds);
    }

    fn end_layer(&mut self) {
        self.layers.pop_clip();
    }

    fn start_transformation(&mut self, transformation: Transformation) {
        self.layers.push_transformation(transformation);
    }

    fn end_transformation(&mut self) {
        self.layers.pop_transformation();
    }

    fn fill_quad(
        &mut self,
        quad: renderer::Quad,
        background: impl Into<Background>,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_quad(quad, background.into(), transformation);
    }

    fn clear(&mut self) {
        self.layers.clear();
    }
}

impl core::text::Renderer for Renderer {
    type Font = Font;
    type Paragraph = Paragraph;
    type Editor = Editor;

    const ICON_FONT: Font = Font::with_name("Iced-Icons");
    const CHECKMARK_ICON: char = '\u{f00c}';
    const ARROW_DOWN_ICON: char = '\u{e800}';

    fn default_font(&self) -> Self::Font {
        self.default_font
    }

    fn default_size(&self) -> Pixels {
        self.default_text_size
    }

    fn fill_paragraph(
        &mut self,
        text: &Self::Paragraph,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();

        layer.draw_paragraph(
            text,
            position,
            color,
            clip_bounds,
            transformation,
        );
    }

    fn fill_editor(
        &mut self,
        editor: &Self::Editor,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_editor(editor, position, color, clip_bounds, transformation);
    }

    fn fill_text(
        &mut self,
        text: core::Text,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_text(text, position, color, clip_bounds, transformation);
    }
}

#[cfg(feature = "geometry")]
impl graphics::geometry::Renderer for Renderer {
    type Geometry = Geometry;
    type Frame = geometry::Frame;

    fn new_frame(&self, size: core::Size) -> Self::Frame {
        geometry::Frame::new(size)
    }

    fn draw_geometry(&mut self, geometry: Self::Geometry) {
        let (layer, transformation) = self.layers.current_mut();

        match geometry {
            Geometry::Live {
                primitives,
                images,
                text,
                clip_bounds,
            } => {
                layer.draw_primitive_group(
                    primitives,
                    clip_bounds,
                    transformation,
                );

                for image in images {
                    layer.draw_image(image, transformation);
                }

                layer.draw_text_group(text, clip_bounds, transformation);
            }
            Geometry::Cache(cache) => {
                layer.draw_primitive_cache(
                    cache.primitives,
                    cache.clip_bounds,
                    transformation,
                );

                for image in cache.images.iter() {
                    layer.draw_image(image.clone(), transformation);
                }

                layer.draw_text_cache(
                    cache.text,
                    cache.clip_bounds,
                    transformation,
                );
            }
        }
    }
}

impl graphics::mesh::Renderer for Renderer {
    fn draw_mesh(&mut self, _mesh: graphics::Mesh) {
        log::warn!("iced_tiny_skia does not support drawing meshes");
    }
}

#[cfg(feature = "image")]
impl core::image::Renderer for Renderer {
    type Handle = core::image::Handle;

    fn measure_image(&self, handle: &Self::Handle) -> crate::core::Size<u32> {
        self.engine.raster_pipeline.dimensions(handle)
    }

    fn draw_image(&mut self, image: core::Image, bounds: Rectangle) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_raster(image, bounds, transformation);
    }
}

#[cfg(feature = "svg")]
impl core::svg::Renderer for Renderer {
    fn measure_svg(
        &self,
        handle: &core::svg::Handle,
    ) -> crate::core::Size<u32> {
        self.engine.vector_pipeline.viewport_dimensions(handle)
    }

    fn draw_svg(&mut self, svg: core::Svg, bounds: Rectangle) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_svg(svg, bounds, transformation);
    }
}

impl compositor::Default for Renderer {
    type Compositor = window::Compositor;
}
