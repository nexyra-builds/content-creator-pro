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
        damage::diff(
            previous,
            current,
            |layer| vec![layer.bounds],
            Layer::damage,
        )
    };

    // Only the last successful presentation describes what is visible.
    // Skip identical frames before waiting on a compositor-owned buffer.
    let visible_damage = surface.layer_stack.front().map(|last| changes(last));
    if visible_damage.as_ref().is_some_and(Vec::is_empty) {
        return Ok(());
    }

    let Ok(mut buffer) = surface.window.buffer_mut() else {
        surface.layer_stack.clear();
        return Err(compositor::SurfaceError::Lost);
    };

    // A double-buffered window may already have the requested page in
    // its back buffer. In that case skip painting but still present it.
    let age = buffer.age();
    // The window system needs the difference from the *visible* frame,
    // which can differ from what needs painting in an older back buffer.
    // Round outwards at fractional DPI and stay inside the physical buffer.
    let updates = visible_damage.as_ref().and_then(|regions| {
        let rect = regions.iter()
            .filter_map(|region| region.intersection(&bounds))
            .reduce(|a, b| a.union(&b))? * viewport.scale_factor() as f32;
        let x = rect.x.floor() as u32;
        let y = rect.y.floor() as u32;
        let right = ((rect.x + rect.width).ceil() as u32).min(physical_size.width);
        let bottom = ((rect.y + rect.height).ceil() as u32).min(physical_size.height);
        Some(softbuffer::Rect {
            x, y,
            width: NonZeroU32::new(right.checked_sub(x)?)?,
            height: NonZeroU32::new(bottom.checked_sub(y)?)?,
        })
    });
    let damage = match age {
        0 => None,
        1 => visible_damage,
        _ => surface
            .layer_stack
            .get(usize::from(age) - 1)
            .map(|old| changes(old)),
    }
    .unwrap_or_else(|| vec![bounds]);

    // Page changes invalidate the backdrop. Paint it and all child
    // controls in one pass, even when smaller regions sort before it.
    let mut damage = if damage
        .iter()
        .any(|region| region.intersection(&bounds) == Some(bounds))
    {
        vec![bounds]
    } else {
        damage::group(damage, bounds)
    };
    // The union of several partial updates can also span the viewport.
    if damage.len() > 1 && damage.contains(&bounds) {
        damage.clear();
        damage.push(bounds);
    }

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

    let presented = match updates {
        Some(rect) if age > 0 => buffer.present_with_damage(&[rect]),
        _ => buffer.present(),
    };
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

    let mut offscreen_buffer: Vec<u32> =
        vec![0; size.width as usize * size.height as usize];

    renderer.draw(
        &mut tiny_skia::PixmapMut::from_bytes(
            bytemuck::cast_slice_mut(&mut offscreen_buffer),
            size.width,
            size.height,
        )
        .expect("Create offscreen pixel map"),
        &mut surface.clip_mask,
        viewport,
        &[Rectangle::with_size(Size::new(
            size.width as f32,
            size.height as f32,
        ))],
        background_color,
        overlay,
    );

    offscreen_buffer.iter().fold(
        Vec::with_capacity(offscreen_buffer.len() * 4),
        |mut acc, pixel| {
            const A_MASK: u32 = 0xFF_00_00_00;
            const R_MASK: u32 = 0x00_FF_00_00;
            const G_MASK: u32 = 0x00_00_FF_00;
            const B_MASK: u32 = 0x00_00_00_FF;

            let a = ((A_MASK & pixel) >> 24) as u8;
            let r = ((R_MASK & pixel) >> 16) as u8;
            let g = ((G_MASK & pixel) >> 8) as u8;
            let b = (B_MASK & pixel) as u8;

            acc.extend([r, g, b, a]);
            acc
        },
    )
}
