//! CC-08, CC-48, CC-50, CC-58. Startup is a window layer only.
//! No media graph, project, timeline or worker can reference this artwork.
use super::Message;
use iced::widget::{Space, column, container, image, row, text};
use iced::{Color, ContentFit, Element, Fill, Size, window};
use resvg::{tiny_skia, usvg};
use std::cell::RefCell;
use std::time::Duration;

pub const END: Duration = Duration::from_millis(2250);
// CC-48 / CC-50. The supplied transparent SVG is the sole horizontal identity.
const BACKDROP: Color = iced::color!(0x071521);
pub const HEADER: &[u8] =
    include_bytes!("../../../assets/brand/concept-04/original-header-on-dark.svg");
pub const ICON: &[u8] = include_bytes!("../../../assets/brand/cc-pro-v7.svg");

/// CC-08. Scale the supplied SVG, preserving its canvas and optical center.
pub(super) fn paint(svg: &[u8], width: u32, height: u32, backdrop: Option<Color>) -> tiny_skia::Pixmap {
    let tree =
        usvg::Tree::from_data(svg, &usvg::Options::default()).expect("embedded Nexyra artwork");
    let mut px = tiny_skia::Pixmap::new(width, height).expect("valid display area");
    if let Some(color) = backdrop {
        let [r, g, b, a] = color.into_rgba8();
        px.fill(tiny_skia::Color::from_rgba8(r, g, b, a));
    }
    let scale = (width as f32 / tree.size().width()).min(height as f32 / tree.size().height());
    let dy = (height as f32 - tree.size().height() * scale) * 0.5;
    let dx = (width as f32 - tree.size().width() * scale) * 0.5;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_row(scale, 0., 0., scale, dx, dy),
        &mut px.as_mut(),
    );
    px
}
/// CC-08. Supply straight-alpha window pixels, independent of the splash logo.
pub fn icon() -> Option<window::Icon> {
    let map = paint(ICON, 256, 256, None);
    let bytes = map
        .pixels()
        .iter()
        .flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        })
        .collect();
    window::icon::from_rgba(bytes, 256, 256).ok()
}

/// CC-58. A cache belongs to one active window size. It is dropped after handoff.
#[derive(Default)]
pub struct Splash(RefCell<Option<Band>>);
struct Band {
    background: Color,
    width: usize,
    height: usize,
    original: image::Handle,
}
impl Band {
    /// CC-48. Rasterize only the static logo strip at the current physical size.
    fn new(width: usize, height: usize, background: Color) -> Self {
        let (w, h) = (width as u32, height as u32);
        let original = image::Handle::from_rgba(w, h, paint(HEADER, w, h, Some(background)).take());
        Self {
            background,
            width,
            height,
            original,
        }
    }
}
/// CC-08 / CC-58. The progress line is the only moving part of startup.
fn tile(width: f32, height: f32, c: Color) -> Element<'static, Message> {
    container(Space::new(width.max(0.), height.max(0.)))
        .style(move |_| container::Style::default().background(c))
        .into()
}
impl Splash {
    /// CC-08 / CC-48 / CC-54 / CC-58. The 3 px line follows completed startup
    /// stages and the minimum display interval; it does not resize the window.
    /// The logo and line share 20% gutters. The editor below is never sampled.
    pub fn layer(
        &self,
        size: Size,
        progress: f32,
        status: &'static str,
        scale: f32,
        preferences: crate::accessibility::Preferences,
    ) -> Element<'static, Message> {
        let (w, h) = (size.width, size.height);
        let d = scale.max(1.);
        // CC-58. Snap shared edges once to keep the 3 px line crisp.
        let snap = |v: f32| (v * d).round() / d;
        let gutter = snap(w * 0.2);
        let span = (w - 2. * gutter).max(0.);
        let bar = (3_f32 / d).min(h);
        let ideal = (span * 488. / 7773. + 48.).min((h - 2. * bar).max(1.));
        let above = snap(((h - ideal) * 0.5).max(0.));
        let band_h = (h - 2. * above).max(0.);
        let foot = snap((h * 0.055).min((above - bar).max(0.)));
        let line = snap(span * progress.clamp(0., 1.));
        let (background, progress) = if preferences.red_light {
            (Color::BLACK, crate::ui::RED)
        } else if preferences.ultra_dark {
            (Color::BLACK, preferences.ink.color())
        } else {
            (BACKDROP, Color::WHITE)
        };
        let pw = (span * d).round().max(1.) as usize;
        let ph = (band_h * d).round().max(1.) as usize;
        let mut cache = self.0.borrow_mut();
        if cache
            .as_ref()
            .is_none_or(|b| b.width != pw || b.height != ph || b.background != background)
        {
            *cache = Some(Band::new(pw, ph, background));
        }
        let logo = cache.as_ref().unwrap().original.clone();
        column![
            tile(w, above, background),
            row![
                tile(gutter, band_h, background),
                iced::widget::button(image(logo)
                    .width(span)
                    .height(band_h)
                    .content_fit(ContentFit::Fill))
                    .padding(0).style(iced::widget::button::text)
                    .on_press(Message::EditorHome),
                tile(gutter, band_h, background)
            ],
            tile(w, above - bar - foot, background),
            row![
                tile(gutter, bar, background),
                tile(line, bar, progress),
                tile(w - gutter - line, bar, background)
            ],
            container(text(status).size(13).color(progress))
                .center_x(w).center_y(foot)
                .style(move |_| container::Style::default().background(background))
        ]
        .width(Fill)
        .height(Fill)
        .into()
    }
}
