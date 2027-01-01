use crate::core::{Color, Rectangle, Size};
use crate::graphics::compositor::{self, Information};
use crate::graphics::damage;
use crate::graphics::error::{self, Error};
use crate::graphics::{self, Viewport};
use crate::{Layer, Renderer, Settings};

use std::collections::VecDeque;
use std::num::NonZeroU32;

#[allow(missing_debug_implementations)]
pub struct Compositor {
    context: softbuffer::Context<Box<dyn compositor::Window>>,
    settings: Settings,
}

#[allow(missing_debug_implementations)]
pub struct Surface {
    window: softbuffer::Surface<
        Box<dyn compositor::Window>,
        Box<dyn compositor::Window>,
    >,
    clip_mask: tiny_skia::Mask,
    layer_stack: VecDeque<Vec<Layer>>,
    background_color: Color,
    scale_factor: f64,
    max_age: u8,
}

impl crate::graphics::Compositor for Compositor {
    type Renderer = Renderer;
    type Surface = Surface;

    async fn with_backend<W: compositor::Window>(
        settings: graphics::Settings,
        compatible_window: W,
        backend: Option<&str>,
    ) -> Result<Self, Error> {
        match backend {
            None | Some("tiny-skia") | Some("tiny_skia") => {
                Ok(new(settings.into(), compatible_window))
            }
            Some(backend) => Err(Error::GraphicsAdapterNotFound {
                backend: "tiny-skia",
                reason: error::Reason::DidNotMatch {
                    preferred_backend: backend.to_owned(),
                },
            }),
        }
    }

    fn create_renderer(&self) -> Self::Renderer {
        Renderer::new(
            self.settings.default_font,
            self.settings.default_text_size,
        )
    }

    fn create_surface<W: compositor::Window + Clone>(
        &mut self,
        window: W,
        width: u32,
        height: u32,
    ) -> Self::Surface {
        let window = softbuffer::Surface::new(
            &self.context,
            Box::new(window.clone()) as _,
        )
        .expect("Create softbuffer surface for window");

        let mut surface = Surface {
            window,
            clip_mask: tiny_skia::Mask::new(width, height)
                .expect("Create clip mask"),
            layer_stack: VecDeque::new(),
            background_color: Color::BLACK,
            scale_factor: 1.0,
            max_age: 1,
        };

        self.configure_surface(&mut surface, width, height);

        surface
    }

    fn configure_surface(
        &mut self,
        surface: &mut Self::Surface,
        width: u32,
        height: u32,
    ) {
        surface
            .window
            .resize(
                NonZeroU32::new(width).expect("Non-zero width"),
                NonZeroU32::new(height).expect("Non-zero height"),
            )
            .expect("Resize surface");

        surface.clip_mask =
            tiny_skia::Mask::new(width, height).expect("Create clip mask");
        surface.layer_stack.clear();
    }

    fn fetch_information(&self) -> Information {
        Information {
            adapter: String::from("CPU"),
            backend: String::from("tiny-skia"),
        }
    }

    fn present<T: AsRef<str>>(
        &mut self,
        renderer: &mut Self::Renderer,
        surface: &mut Self::Surface,
        viewport: &Viewport,
        background_color: Color,
        overlay: &[T],
    ) -> Result<(), compositor::SurfaceError> {
        present(renderer, surface, viewport, background_color, overlay)
    }

    fn screenshot<T: AsRef<str>>(
        &mut self,
        renderer: &mut Self::Renderer,
        surface: &mut Self::Surface,
        viewport: &Viewport,
        background_color: Color,
        overlay: &[T],
    ) -> Vec<u8> {
        screenshot(renderer, surface, viewport, background_color, overlay)
    }
}

pub fn new<W: compositor::Window>(
    settings: Settings,
    compatible_window: W,
) -> Compositor {
    #[allow(unsafe_code)]
    let context = softbuffer::Context::new(Box::new(compatible_window) as _)
        .expect("Create softbuffer context");

    Compositor { context, settings }
}

pub fn present<T: AsRef<str>>(
    renderer: &mut Renderer,
    surface: &mut Surface,
    viewport: &Viewport,
    background_color: Color,
    overlay: &[T],
) -> Result<(), compositor::SurfaceError> {
    let physical_size = viewport.physical_size();
    let bounds = Rectangle::with_size(viewport.logical_size());

    // CC-49. No older buffer can be reused across a scale or backdrop
    // change. Debug overlays also draw outside the recorded layers.
    if surface.background_color != background_color
        || surface.scale_factor != viewport.scale_factor()
        || !overlay.is_empty()
    {
        surface.layer_stack.clear();
    }

    let current = renderer.layers();
    let changes = |previous: &[Layer]| {
        // CC-49 / CC-51. Scrolling a card into view adds clip layers before
        // the viewer and timeline. Compare their matching suffix in place
        // so an insertion doesn't invalidate every subsequent panel. Still
        // diff the contents of each pair, even if their clip bounds match.
        let suffix = if previous.len() == current.len() {
            0
        } else {
            previous.iter().rev().zip(current.iter().rev())
                .take_while(|(a, b)| a.bounds == b.bounds)
                .count()
        };
        let (old, old_tail) = previous.split_at(previous.len() - suffix);
        let (new, new_tail) = current.split_at(current.len() - suffix);
        // A layer's clip may cover the entire window even when only a
        // single card is painted. Diff added and removed content against
        // an empty layer with the same clip, including both sides of a move.
        let painted = |layer: &Layer| Layer::damage(
            &Layer { bounds: layer.bounds, ..Layer::default() }, layer,
        );
        let mut regions = damage::diff(old, new, painted, |a, b| {
            if a.bounds == b.bounds {
                Layer::damage(a, b)
            } else {
                let mut changed = painted(a);
                changed.extend(painted(b));
                changed
            }
        });
        for (a, b) in old_tail.iter().zip(new_tail) {
            regions.extend(Layer::damage(a, b));
        }
        regions
    };

    // CC-49 / CC-51. Uncovering a native chooser can invalidate the actual
    // window even when its retained layers are identical. Reuse the painted
    // buffer but still present it on redraw so exposed regions are restored.
    let Ok(mut buffer) = surface.window.buffer_mut() else {
        surface.layer_stack.clear();
        return Err(compositor::SurfaceError::Lost);
    };

    // A double-buffered window may already have the requested page in
    // its back buffer. In that case skip painting but still present it.
    let age = buffer.age();
    let damage = match age {
        0 => None,
        _ => surface
            .layer_stack
            .get(usize::from(age) - 1)
            .map(|old| changes(old)),
    }
    .unwrap_or_else(|| vec![bounds]);

    // CC-49. Group on the device-pixel grid. The damage grouper discards
    // subpixel strips, which can still cover a full column or row at HiDPI.
    // Round outward to include antialiasing coverage at the dirty edges.
    let scale = viewport.scale_factor() as f32;
    let physical_bounds = Rectangle::with_size(Size::new(
        physical_size.width as f32,
        physical_size.height as f32,
    ));
    // Page changes invalidate the backdrop. Paint it and all child
    // controls in one pass, even when smaller regions sort before it.
    let mut damage = if damage
        .iter()
        .any(|region| region.intersection(&bounds) == Some(bounds))
    {
        vec![physical_bounds]
    } else {
        let physical_damage = damage.into_iter().filter_map(|region| {
            let region = region.intersection(&bounds)? * scale;
            let x = region.x.floor();
            let y = region.y.floor();
            Some(Rectangle {
                x,
                y,
                width: (region.x + region.width).ceil() - x,
                height: (region.y + region.height).ceil() - y,
            })
        }).collect();
        damage::group(physical_damage, physical_bounds)
    };
    // The union of several partial updates can also span the viewport.
    if damage.len() > 1 && damage.contains(&physical_bounds) {
        damage.clear();
        damage.push(physical_bounds);
    }

    // CC-49 / CC-59. Grouping by center can leave smaller regions entirely
    // covered by a later large panel. Paint their pixels only once.
    damage.sort_unstable_by(|a, b| b.area().total_cmp(&a.area()));
    let mut distinct = Vec::with_capacity(damage.len());
    for mut region in damage {
        // Overlapping child damage can cause the same card, chart and
        // backdrop to be painted several times. Merge if the union costs
        // no more pixels than separate passes, including shared edges.
        let mut i = 0;
        while i < distinct.len() {
            let union = region.union(&distinct[i]);
            if union.area() <= region.area() + distinct[i].area() {
                region = union;
                let _ = distinct.swap_remove(i);
                i = 0;
            } else {
                i += 1;
            }
        }
        distinct.push(region);
    }
    // An outer scroll can invalidate several strips and a scrollbar.
    // Collapse the whole set when even the gaps fit its pixel budget.
    if distinct.len() > 1 {
        let union = distinct.iter().copied().reduce(|a, b| a.union(&b)).unwrap();
        if union.area() <= distinct.iter().map(|r| r.area()).sum::<f32>() {
            distinct.clear();
            distinct.push(union);
        }
    }
    let damage: Vec<_> = distinct.into_iter().map(|region| region * scale.recip()).collect();
    if !damage.is_empty() {
        let mut pixels = tiny_skia::PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(&mut buffer),
            physical_size.width,
            physical_size.height,
        )
        .expect("Create pixel map");

        renderer.draw(
            &mut pixels,
            &mut surface.clip_mask,
            viewport,
            &damage,
            background_color,
            overlay,
        );
    }

    // Native expose regions are not part of the widget damage list. Publish
    // the complete retained buffer after painting only the changed pixels;
    // otherwise closing a native dialog can leave stale window contents.
    let presented = buffer.present();
    if presented.is_err() {
        surface.layer_stack.clear();
        return Err(compositor::SurfaceError::Lost);
    }
    if overlay.is_empty() {
        surface.background_color = background_color;
        surface.scale_factor = viewport.scale_factor();
        surface.max_age = surface.max_age.max(age);
        surface.layer_stack.push_front(renderer.layers().to_vec());
        surface.layer_stack.truncate(usize::from(surface.max_age));
    }
    Ok(())
}

pub fn screenshot<T: AsRef<str>>(
    renderer: &mut Renderer,
    surface: &mut Surface,
    viewport: &Viewport,
    background_color: Color,
    overlay: &[T],
) -> Vec<u8> {
    let size = viewport.physical_size();
    let bounds = Rectangle::with_size(viewport.logical_size());
    // CC-49 / CC-58 / CC-59. Modal capture previously rerasterized the whole
    // window synchronously. Copy a known-aged software buffer and repair only
    // its damage in private memory. Never mutate/present the compositor-owned
    // buffer or change its age/history during a screenshot.
    let retained = if overlay.is_empty() && background_color.a == 1.0
        && surface.background_color == background_color
        && surface.scale_factor == viewport.scale_factor()
    {
        surface.window.buffer_mut().ok().and_then(|buffer| {
            let age = buffer.age();
            if age == 0 || buffer.width().get() != size.width
                || buffer.height().get() != size.height {
                return None;
            }
            let previous = surface.layer_stack.get(usize::from(age) - 1)?;
            let changes = damage::diff(previous, renderer.layers(),
                |layer| vec![layer.bounds], Layer::damage);
            // Softbuffer owns XRGB pixels; restore opaque alpha before any
            // blended damage is drawn into the private premultiplied image.
            Some((buffer.iter().map(|pixel| *pixel | 0xff00_0000).collect(), changes))
        })
    } else { None };
    let reused = retained.is_some();
    let (mut offscreen_buffer, regions) = retained.unwrap_or_else(||
        (vec![0; size.width as usize * size.height as usize], vec![bounds]));
    let regions = if regions.iter().any(|region| region.intersection(&bounds) == Some(bounds)) {
        vec![bounds]
    } else {
        let scale = viewport.scale_factor() as f32;
        let physical_bounds = Rectangle::with_size(Size::new(size.width as f32, size.height as f32));
        let physical_damage = regions.into_iter().filter_map(|region| {
            let region = region.intersection(&bounds)? * scale;
            let x = region.x.floor();
            let y = region.y.floor();
            Some(Rectangle {
                x,
                y,
                width: (region.x + region.width).ceil() - x,
                height: (region.y + region.height).ceil() - y,
            })
        }).collect();
        damage::group(physical_damage, physical_bounds).into_iter()
            .map(|region| region * scale.recip()).collect()
    };
    if !regions.is_empty() {
        renderer.draw(
            &mut tiny_skia::PixmapMut::from_bytes(
                bytemuck::cast_slice_mut(&mut offscreen_buffer), size.width, size.height,
            ).expect("Create offscreen pixel map"),
            &mut surface.clip_mask, viewport, &regions, background_color, overlay,
        );
    }
    // A fixed output allocation permits a single vectorizable channel pass;
    // appending four bytes per pixel repeatedly checked the vector capacity.
    let mut rgba = vec![0; offscreen_buffer.len() * 4];
    for (pixel, output) in offscreen_buffer.into_iter().zip(rgba.chunks_exact_mut(4)) {
        output.copy_from_slice(&[
            (pixel >> 16) as u8, (pixel >> 8) as u8, pixel as u8,
            if reused { 255 } else { (pixel >> 24) as u8 },
        ]);
    }
    rgba
}
