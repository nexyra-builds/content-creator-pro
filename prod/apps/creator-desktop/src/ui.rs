//! CC-47–CC-54 / CC-81. Interactive workspace structure and honest availability states.
//! Timeline navigation operates on the selected container duration, never sample clips.
mod acoustic;
mod locale;
use locale::{text, text_input, checkbox, pick_list};
pub(crate) use locale::{translate, LOCALE};
mod performance_page;
mod export_page;
mod modal_card;
mod settings;
use super::performance::Msg as Perf;
use super::{ACOUSTIC_TRACING, Editor, Intent, Message as M, Panel as P, icons::glyph, launch};
use iced::advanced::text::Shaping;
use iced::widget::{
    self as w, Space, button, canvas, column, container, horizontal_space, opaque, row, scrollable,
    stack, svg, tooltip, vertical_space,
};
use iced::{
    Background, Border, Center, Color, Degrees, Element, Fill, Point, Rectangle, Renderer, Size,
    Theme, gradient, mouse,
};
use settings::settings;
pub(super) use settings::SHORTCUTS;
type El<'a> = Element<'a, M>;
// CC-55. Only the chosen control and the window share this one-shot effect.
// Measure at draw time so resizing, display scale and scrolling stay aligned.
pub(super) const GUIDE_TIME: std::time::Duration = std::time::Duration::from_secs(7);
#[derive(Clone)]
pub(super) struct Spotlight {
    pub target: &'static str,
    pub start: std::time::Instant,
    pub id: &'static str,
    pub keys: String,
    pub capturing: bool,
    pub bounds: std::rc::Rc<std::cell::Cell<Option<Rectangle>>>,
    pub window: std::rc::Rc<std::cell::Cell<Size>>,
    pub frame: Option<GuideFrame>,
}
#[derive(Clone, Debug)]
pub(super) struct GuideFrame {
    pub rect: Rectangle,
    pub shown: std::time::Instant,
    pub background: Option<(std::time::Instant, w::image::Handle)>,
    pub item: w::image::Handle,
    pub halo: w::image::Handle,
}
macro_rules! locate {
    ($editor:expr, $target:expr, $widget:expr) => {{
        let content: El<'_> = $widget.into();
        if let Some(spot) = &$editor.spotlight && spot.target == $target {
            Element::new(MenuKeys { dilation_edit: false, motion: false,
                content, active: false, rename_bounds: None,
                spotlight: Some(spot.clone()), translation: Some(iced::Vector::ZERO), track: None,
            })
        } else { content }
    }};
}
// CC-55.01–02. A transient menu owns keyboard input before a previously
// focused editor field can consume it. Keep this wrapper mounted so opening
// and closing a menu does not replace the workspace's widget state tree.
struct MenuKeys<'a> {
    dilation_edit: bool,
    motion: bool,
    content: El<'a>,
    active: bool,
    rename_bounds: Option<Rectangle>,
    spotlight: Option<Spotlight>,
    translation: Option<iced::Vector>,
    // Visible row, visible row count, optional normalized clip start and length.
    track: Option<(f32, f32, Option<(f32, f32)>)>,
}
impl iced::advanced::Widget<M, Theme, Renderer> for MenuKeys<'_> {
    fn tag(&self) -> iced::advanced::widget::tree::Tag {
        iced::advanced::widget::tree::Tag::of::<Option<(Point,std::time::Instant)>>()
    }
    fn state(&self) -> iced::advanced::widget::tree::State {
        iced::advanced::widget::tree::State::new(None::<(Point,std::time::Instant)>)
    }
    fn size(&self) -> Size<iced::Length> { self.content.as_widget().size() }
    fn size_hint(&self) -> Size<iced::Length> { self.content.as_widget().size_hint() }
    fn children(&self) -> Vec<iced::advanced::widget::Tree> {
        vec![iced::advanced::widget::Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut iced::advanced::widget::Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn layout(&self, tree: &mut iced::advanced::widget::Tree, renderer: &Renderer,
        limits: &iced::advanced::layout::Limits) -> iced::advanced::layout::Node {
        self.content.as_widget().layout(&mut tree.children[0], renderer, limits)
    }
    fn draw(&self, tree: &iced::advanced::widget::Tree, renderer: &mut Renderer,
        theme: &Theme, style: &iced::advanced::renderer::Style,
        layout: iced::advanced::Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle) {
        if let Some(spot) = &self.spotlight && !spot.capturing {
            if self.translation.is_none() {
                spot.window.set(layout.bounds().size());
                spot.bounds.set(None);
            } else {
                let mut b = layout.bounds();
                // Magnify only the relevant part of the timeline canvas.
                if let Some((index, count, clip)) = self.track {
                    let label = (b.width * 0.09).clamp(86., 114.);
                    let line = ((b.height - 32.) / count).max(1.);
                    b.y += 32. + index * line + 3.;
                    b.height = (line - 6.).max(1.);
                    if let Some((start, len)) = clip {
                        let span = (b.width - label - 14.).max(1.);
                        b.x += label + start * span;
                        b.width = (len * span).clamp(10., 180.);
                    } else {
                        b.x += 5.;
                        b.width = label - 10.;
                    }
                }
                spot.bounds.set(Some(b + self.translation.unwrap_or_default()));
            }
        }
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
        // CC-58. A small local press ring preserves glyphs and hit regions.
        if self.motion && let Some((at,start)) = *tree.state.downcast_ref::<Option<(Point,std::time::Instant)>>() {
            use iced::advanced::{Renderer as _, renderer::Quad};
            let t = (start.elapsed().as_secs_f32()/0.10).min(1.);
            let radius = 5. + 9.*t*(2.-t);
            renderer.fill_quad(Quad {
                bounds: Rectangle::new(Point::new(at.x-radius,at.y-radius),Size::new(radius*2.,radius*2.)),
                border: Border::default().rounded(radius).width(1.5).color(tone(theme,CYAN).scale_alpha(0.65*(1.-t))),
                ..Default::default()
            }, Color::TRANSPARENT);
        }
        // CC-55. The first destination draw already knows the control bounds.
        // Give immediate feedback above flyouts, outside the sharp crop, while
        // capture and the background worker prepare the animated layers.
        if self.translation.is_none() && let Some(spot) = &self.spotlight
            && let Some(rect) = spot.bounds.get()
        {
            use iced::advanced::{Renderer as _, renderer::Quad};
            let alpha = spot.frame.as_ref().map_or(1., |frame|
                (1. - frame.shown.elapsed().as_secs_f32() / 0.10).max(0.));
            if alpha > 0. {
                renderer.with_layer(layout.bounds(), |r| {
                    r.fill_quad(Quad {
                        bounds: rect.expand(4.),
                        border: Border::default().rounded(7).width(2.)
                            .color(tone(theme, CYAN).scale_alpha(0.82 * alpha)),
                        ..Default::default()
                    }, Color::TRANSPARENT);
                });
            }
        }
    }
    fn operate(&self, tree: &mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>, renderer: &Renderer,
        operation: &mut dyn iced::advanced::widget::Operation) {
        self.content.as_widget().operate(&mut tree.children[0], layout, renderer, operation);
    }
    fn on_event(&mut self, tree: &mut iced::advanced::widget::Tree, event: iced::Event,
        layout: iced::advanced::Layout<'_>, cursor: mouse::Cursor, renderer: &Renderer,
        clipboard: &mut dyn iced::advanced::Clipboard, shell: &mut iced::advanced::Shell<'_, M>,
        viewport: &Rectangle) -> iced::event::Status {
        if self.spotlight.is_some() && self.translation.is_none() {
            match &event {
                iced::Event::Mouse(mouse::Event::ButtonPressed(_))
                | iced::Event::Touch(iced::touch::Event::FingerPressed { .. })
                | iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape), ..
                }) => {
                    shell.publish(M::HideGuide);
                    return iced::event::Status::Captured;
                }
                iced::Event::Mouse(mouse::Event::WheelScrolled { .. }) =>
                    return iced::event::Status::Captured,
                _ => {}
            }
        }
        // Commit the ruler field without consuming the click on the next
        // control. Enter is handled by TextInput, Esc abandons the draft.
        if self.dilation_edit {
            use iced::keyboard::{Event::KeyPressed, Key::Named, key};
            let commit=match &event {
                iced::Event::Mouse(mouse::Event::ButtonPressed(_)) if !cursor.is_over(layout.bounds())=>Some(true),
                iced::Event::Touch(iced::touch::Event::FingerPressed{position,..})
                    if !layout.bounds().contains(*position)=>Some(true),
                iced::Event::Window(iced::window::Event::Unfocused)
                    | iced::Event::Keyboard(KeyPressed{key:Named(key::Named::Tab),..})=>Some(true),
                iced::Event::Keyboard(KeyPressed{key:Named(key::Named::Escape),..})=>Some(false),
                _=>None,
            };
            if let Some(save)=commit {shell.publish(M::EndDilation(save));}
        }
        if let Some(bounds) = self.rename_bounds {
            let finish = match &event {
                iced::Event::Mouse(mouse::Event::ButtonPressed(_)) if !cursor.is_over(bounds) => Some(true),
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {key:iced::keyboard::Key::Named(key), ..}) =>
                    match key {
                        iced::keyboard::key::Named::Escape => Some(false),
                        iced::keyboard::key::Named::Enter | iced::keyboard::key::Named::Tab => Some(true),
                        _ => None,
                    },
                _ => None,
            };
            if let Some(save) = finish {
                shell.publish(M::EndRename(save));
                return iced::event::Status::Captured;
            }
        }
        if self.active && let iced::Event::Keyboard(event) = &event {
            if let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event {
                shell.publish(M::KeyPressed(key.clone(), *modifiers));
            }
            return iced::event::Status::Captured;
        }
        // CC-48.06. Only touch in the empty margin can expand a compact
        // button. Preserve exact hits, scroll gestures and text/drag targets.
        let mut cursor=cursor;
        if self.translation.is_none() && let iced::Event::Touch(
            iced::touch::Event::FingerPressed{position,..} | iced::touch::Event::FingerLifted{position,..}
        )=&event {
            cursor=mouse::Cursor::Available(*position);
            let hit=|at|self.content.as_widget().mouse_interaction(&tree.children[0],layout,
                mouse::Cursor::Available(at),viewport,renderer);
            if hit(*position)==mouse::Interaction::None {
                'search: for radius in [2.,4.,6.,8.,10.,12.,14.,16.,18.,20.,22.] {
                    for (dx,dy) in [(0.,-1.),(0.,1.),(-1.,0.),(1.,0.)] {
                        let point=*position+iced::Vector::new(radius*dx,radius*dy);
                        if viewport.contains(point) && hit(point)==mouse::Interaction::Pointer {
                            cursor=mouse::Cursor::Available(point);
                            break 'search;
                        }
                    }
                }
            }
        }
        let press = tree.state.downcast_mut::<Option<(Point,std::time::Instant)>>();
        if !self.motion { *press=None; }
        else if matches!(event,iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | iced::Event::Touch(iced::touch::Event::FingerPressed{..}))
            && self.content.as_widget().mouse_interaction(&tree.children[0],layout,cursor,viewport,renderer)==mouse::Interaction::Pointer {
            *press=cursor.position().map(|p|(p,std::time::Instant::now()));
            shell.request_redraw(iced::window::RedrawRequest::NextFrame);
        } else if let iced::Event::Window(iced::window::Event::RedrawRequested(now))=event
            && let Some((_,start))=*press {
            if now.saturating_duration_since(start).as_millis()<100 {
                shell.request_redraw(iced::window::RedrawRequest::At(now+std::time::Duration::from_millis(16)));
            } else {*press=None;}
        }
        // CC-81. Canvas 0.13 forwards mouse input but not frame events. While
        // the pointer rests in an edge zone, advance that same drag at the
        // current cursor position. Never start a second drag or a polling job.
        let child = &mut tree.children[0];
        if let iced::advanced::widget::tree::State::Some(state) = &child.state
            && let Some(drag) = state.downcast_ref::<TrackCache>()
        {
            let event = match event {
                iced::Event::Window(iced::window::Event::Unfocused) if drag.dragging =>
                    iced::Event::Mouse(mouse::Event::CursorLeft),
                iced::Event::Window(iced::window::Event::RedrawRequested(_)) if drag.pan.is_some() => {
                    let Some(position) = cursor.position() else {return iced::event::Status::Ignored};
                    iced::Event::Mouse(mouse::Event::CursorMoved { position })
                }
                other => other,
            };
            let status = self.content.as_widget_mut().on_event(child, event, layout, cursor,
                renderer, clipboard, shell, viewport);
            if child.state.downcast_ref::<TrackCache>().pan.is_some() {
                shell.request_redraw(iced::window::RedrawRequest::At(
                    std::time::Instant::now() + std::time::Duration::from_millis(16)));
            }
            return status;
        }
        self.content.as_widget_mut().on_event(child, event, layout, cursor,
            renderer, clipboard, shell, viewport)
    }
    fn mouse_interaction(&self, tree: &iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>, cursor: mouse::Cursor, viewport: &Rectangle,
        renderer: &Renderer) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }
    fn overlay<'a>(&'a mut self, tree: &'a mut iced::advanced::widget::Tree,
        layout: iced::advanced::Layout<'_>, renderer: &Renderer, translation: iced::Vector)
        -> Option<iced::advanced::overlay::Element<'a, M, Theme, Renderer>> {
        if self.translation.is_some() { self.translation = Some(translation); }
        let overlay = self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, translation);
        // CC-51 / CC-55. Top menus are drawn in the window stack.
        // Suppress the higher Iced tooltip layer for the entire flyout,
        // including Open Recent, without rebuilding the editor beneath.
        if self.active || (self.translation.is_none() && self.spotlight.is_some()) {
            None
        } else {
            overlay
        }
    }
}
// CC-48 / CC-50 / CC-51. The supplied SVG embeds a large bitmap. Rasterize
// it once during startup, instead of decoding it for each panel width.
pub(super) static WORDMARK: std::sync::LazyLock<w::image::Handle> =
    std::sync::LazyLock::new(|| {
        let mark = launch::paint(launch::HEADER, 2488, 156, None);
        let mut rgba = Vec::with_capacity(mark.data().len());
        for pixel in mark.pixels() {
            let c = pixel.demultiply();
            rgba.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
        w::image::Handle::from_rgba(mark.width(), mark.height(), rgba)
    });
// CC-55 / CC-58. Embedded transparent acknowledgement artwork has a stable
// image identity so redraws reuse the renderer's decoded-image cache.
pub(super) static REPORT_THANK_YOU: std::sync::LazyLock<w::image::Handle> =
    std::sync::LazyLock::new(|| {
        let bytes = include_bytes!("../../../assets/brand/report-thank-you.png");
        match image::load_from_memory_with_format(bytes, image::ImageFormat::Png) {
            Ok(image) => {
                let rgba = image.into_rgba8();
                w::image::Handle::from_rgba(rgba.width(), rgba.height(), rgba.into_raw())
            }
            Err(_) => w::image::Handle::from_bytes(bytes.as_slice()),
        }
    });
// CC-147. One shared still for the editable template, never a project frame.
pub(super) static WAVES_POSTER: std::sync::OnceLock<w::image::Handle> = std::sync::OnceLock::new();
// CC-51 / CC-55. Shape these fixed labels once. Button bounds and flyout
// anchors share the same font size, widths, inset and 10-logical-pixel gaps.
const MENU_INSET: f32 = 10.;
const MENU_GAP: f32 = 10.;
const MENU_TEXT_SIZE: f32 = 12.;
static MENU_WIDTHS: [std::sync::OnceLock<[f32; 3]>; 18] = [const { std::sync::OnceLock::new() }; 18];
pub const RAIL: [&str; 8] = [
    "Media",
    "Text",
    "Captions",
    "Focus",
    "Background",
    "Video",
    "Audio",
    "Clean up",
];
pub const TICKETS: [&str; 8] = [
    "CC-84", "CC-99", "CC-112", "CC-92", "CC-101", "CC-85", "CC-119", "CC-117",
];
const LINE: Color = iced::color!(0x244761);
const PANEL: Color = iced::color!(0x0c2030);
const INK: Color = iced::color!(0xe7f0f8);
const SUB: Color = iced::color!(0x9bb0c3);
const CYAN: Color = iced::color!(0x43e4ef);
const DEEP: Color = iced::color!(0x050914);
const PALE: Color = iced::color!(0x183149);
fn blend(a: Color, b: Color) -> Background {
    Background::Gradient(
        gradient::Linear::new(Degrees(120.))
            .add_stop(0., a)
            .add_stop(1., b)
            .into(),
    )
}
fn face(
    background: impl Into<Background>,
    line: Color,
    round: f32,
    weight: f32,
) -> container::Style {
    container::Style::default()
        .background(background)
        .color(INK)
        .border(Border::default().color(line).width(weight).rounded(round))
}
const MATTE: Color = iced::color!(0x101010);
const EDGE: Color = iced::color!(0x343434);
// CC-49 / CC-56. Red light is a display preference. The two neutrals
// separate surfaces even with the accent removed.
const SLATE: Color = iced::color!(0x121518);
const RED_EDGE: Color = iced::color!(0x642326);
pub(super) const RED: Color = iced::color!(0xbf4142);
pub(super) const RED_INK: Color = iced::color!(0xe6ceca);
fn mono(theme: &Theme) -> bool {
    theme.palette().background == Color::BLACK
}
fn tone(theme: &Theme, normal: Color) -> Color {
    if theme.palette().primary == RED {
        if normal == SUB { iced::color!(0xbba5a2) }
        else if normal == INK { RED_INK }
        else { iced::color!(0xef8480) }
    } else if mono(theme) {
        theme.palette().text
    } else {
        normal
    }
}
fn surface(
    theme: &Theme,
    normal: impl Into<Background>,
    line: Color,
    radius: f32,
    weight: f32,
    raised: bool,
) -> container::Style {
    if theme.palette().primary == RED {
        face(if raised { SLATE } else { Color::BLACK }, RED_EDGE, radius, weight.min(1.))
            .color(RED_INK)
    } else if mono(theme) {
        face(
            if raised { MATTE } else { Color::BLACK },
            EDGE,
            radius,
            weight.min(1.),
        )
        .color(theme.palette().text)
    } else {
        face(normal, line, radius, weight)
    }
}
fn panel(t: &Theme) -> container::Style {
    surface(t, blend(iced::color!(0x12273e), PANEL), LINE, 17., 1., true)
}
fn quiet(t: &Theme) -> container::Style {
    surface(t, iced::color!(0x091b2a), LINE, 8., 1., false)
}
fn hint<'a>(s: impl Into<String>) -> w::Text<'a> {
    text(s.into()).size(12.5).style(|t| w::text::Style {
        color: Some(tone(t, SUB)),
    })
}
fn title<'a>(s: &'static str) -> w::Text<'a> {
    text(s).size(15).style(|t| w::text::Style {
        color: Some(tone(t, INK)),
    })
}
/// Preserve button roles in matte mode with outlines and an inset fill.
fn style(t: &Theme, state: u8, s: button::Status) -> button::Style {
    if matches!(s, button::Status::Disabled) {
        return button::Style {
            background: Some(t.palette().background.into()),
            text_color: t.palette().text.scale_alpha(0.78),
            border: Border::default().rounded(32).width(1.).color(t.palette().text.scale_alpha(0.3)),
            ..Default::default()
        };
    }
    if t.palette().primary == RED {
        let active = state == 2 && !matches!(s, button::Status::Disabled);
        let hover = matches!(s, button::Status::Hovered | button::Status::Pressed);
        let (fill, line) = if active {
            (blend(if hover { RED } else { iced::color!(0x942b2f) }, RED_EDGE), RED)
        } else if hover {
            (iced::color!(0x32191c).into(), RED)
        } else if state == 1 {
            (Color::BLACK.into(), RED_EDGE)
        } else {
            (Color::TRANSPARENT.into(), Color::TRANSPARENT)
        };
        return button::Style {
            background: Some(if active || hover { fill.scale_alpha(0.8) } else { fill }),
            text_color: if active { iced::color!(0xffe5dd) } else { RED_INK },
            border: Border::default().rounded(32).width(1.).color(line),
            shadow: if active {
                iced::Shadow {
                    color: Color { a: 0.16, ..RED },
                    blur_radius: 3.,
                    ..Default::default()
                }
            } else { Default::default() },
        };
    }
    if mono(t) {
        let ink = t.palette().text;
        let hover = matches!(s, button::Status::Hovered | button::Status::Pressed);
        let selected = state == 2;
        let stroke = match (state, hover) {
            (2, _) => ink,
            (_, true) => iced::color!(0x969696),
            (1, _) => EDGE,
            _ => Color::TRANSPARENT,
        };
        return button::Style {
            background: Some(
                if hover || state > 0 {
                    Color::BLACK
                } else {
                    Color::TRANSPARENT
                }
                .into(),
            ),
            text_color: ink,
            border: Border::default()
                .rounded(32)
                .color(stroke)
                .width(if selected { 1.65 } else { 1. }),
            ..Default::default()
        };
    }
    let bg = match (state, s) {
        (_, button::Status::Pressed) => iced::color!(0x255e94).into(),
        (2, button::Status::Hovered) => blend(iced::color!(0x7280ff), iced::color!(0x24b5ff)),
        (2, _) => blend(iced::color!(0x6170ff), iced::color!(0x0fa5fa)),
        (_, button::Status::Hovered) => iced::color!(0x234962).into(),
        (1, _) => PALE.into(),
        _ => Color::TRANSPARENT.into(),
    };
    button::Style {
        background: Some(bg),
        text_color: if state == 2 { Color::WHITE } else { INK },
        border: Border::default().rounded(32),
        ..Default::default()
    }
}
fn pill<'a>(label: &'a str, msg: M, state: u8) -> w::Button<'a, M> {
    button(
        container(text(label).size(13))
            .center_x(Fill)
            .center_y(Fill),
    )
    .height(33)
    .width(92)
    .padding([0, 5])
    .style(move |t, s| style(t, state, s))
    .on_press(msg)
}
fn act(icon: &'static str, label: &'static str, msg: M, state: u8) -> w::Button<'static, M> {
    button(
        container(
            row![glyph(icon).width(18).height(18), text(label).size(13)]
                .spacing(7)
                .align_y(Center),
        )
        .center_x(Fill)
        .center_y(Fill),
    )
    .height(36)
    .width(104)
    .padding(0)
    .style(move |t, s| style(t, state, s))
    .on_press(msg)
}
fn tool(id: &'static str, msg: M, active: bool, side: f32) -> El<'static> {
    tooltip(
        button(
            container(
                glyph(id)
                    .width((side * 0.60).min(23.))
                    .height((side * 0.60).min(23.)),
            )
            .center_x(Fill)
            .center_y(Fill),
        )
        .width(side)
        .height(side)
        .padding(0)
        .style(move |t, s| style(t, if active { 2 } else { 0 }, s))
        .on_press(msg),
        text(id).size(12),
        tooltip::Position::Top,
    )
    .gap(3)
    .padding(7)
    .style(quiet)
    .into()
}
fn open(title: &'static str, id: &'static str) -> M {
    M::Show(P::Action(title, id))
}
static ICON: std::sync::LazyLock<svg::Handle> =
    std::sync::LazyLock::new(|| svg::Handle::from_memory(launch::ICON));

// CC-51.01 / .03. The compact icon and full wordmark share one destination.
fn art(content: impl Into<El<'static>>) -> El<'static> {
    tooltip(
        button(content).padding(0).style(button::text).on_press(M::EditorHome),
        text("Back to timeline").size(12),
        tooltip::Position::Bottom,
    ).gap(3).padding(7).style(quiet).into()
}
fn loaded(e: &Editor) -> Option<&super::session::Asset> {
    e.session.selected.and_then(|i| e.session.items.get(i))
}
fn short(s: &str, limit: usize) -> String {
    if s.chars().count() <= limit {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(limit).collect::<String>())
    }
}
fn scroll_area<'a>(content: impl Into<El<'a>>) -> w::Scrollable<'a, M> {
    scrollable(content)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(7).scroller_width(5),
        ))
        .style(|t, s| {
            let mut style = scrollable::default(t, s);
            style.vertical_rail.background = None;
            style.vertical_rail.scroller.color = match s {
                scrollable::Status::Active => {
                    if t.palette().primary == RED {
                        RED
                    } else if mono(t) {
                        iced::color!(0x656565)
                    } else {
                        iced::color!(0x38566e)
                    }
                }
                _ => tone(t, SUB),
            };
            style
        })
}

fn header_mark(width: f32, hidden: bool) -> f32 {
    let reserved = if hidden { 921. } else { 872. };
    let available = (width - reserved).min(width * 0.33).min(468.);
    if available >= 294. { available } else { 0. }
}
/// CC-51.01. Share the window's Revision 7 SVG even when the title is collapsed.
fn header(e: &Editor, h: f32, width: f32) -> El<'static> {
    let label = e
        .session
        .document
        .as_ref()
        .or_else(|| if e.session.workspace.is_none() { e.session.file.as_ref() } else { None })
        .and_then(|p| p.file_stem())
        .and_then(|n| n.to_str())
        .unwrap_or("Untitled project");
    let narrow = width < 640.;
    let gap = (width * 0.008).clamp(3., 11.);
    let side = (width * 0.055).clamp(29., 36.);
    let inset = (width * 0.012).clamp(5., 17.);
    // CC-48 / CC-51. The app icon lives beside File in the top bar.
    // Start the wordmark and project text at the normal header inset.
    let mut items = row![].spacing(gap).align_y(Center);
    // Allocate the header from the outside in. Preserve the controls before
    // spending the remaining space on the long wordmark and document name.
    // CC-51.01 / CC-55.01. File and Help live in the permanent window
    // bar; the editor header keeps project and editing controls only.
    let wordmark_width = header_mark(width, e.panel == P::Hidden);
    if wordmark_width >= 294. {
        items = items.push(
            art(w::image(WORDMARK.clone())
                .width(wordmark_width)
                .height(h * 0.56)
                .content_fit(iced::ContentFit::Contain)),
        );
    }
    if width >= 842. {
        // CC-51.01. Use the same guarded Open command as File and the
        // keyboard. Keep the chooser in the existing header allocation.
        let state = if e.auto_save_in_flight {
            "Saving in background"
        } else if e.session.dirty {
            "Unsaved changes"
        } else if e.session.maintenance_pending {
            "Saved · Backup pending"
        } else if e.session.file.is_some() {
            "Saved"
        } else {
            "New project"
        };
        items = items.push(
            tooltip(
                button(
                    row![
                        glyph("Media").width(16).height(16),
                        text(short(label, 13))
                            .size(13)
                            .width(Fill)
                            .wrapping(iced::widget::text::Wrapping::None),
                        text(if e.auto_save_in_flight { "…" } else if e.session.dirty { "•" } else { "" }).size(13)
                    ]
                    .spacing(5)
                    .align_y(Center),
                )
                .width(156)
                .padding([6, 9])
                .style(|t, s| style(t, 1, s))
                .on_press(M::Intent(Intent::Open)),
                text(format!("{label} · {state} · Open another project")).size(12),
                tooltip::Position::Bottom,
            )
            .style(panel),
        );
    }
    items = items
        .push(horizontal_space())
        .push(tool("Select", M::Mode(false), !e.pan, side))
        .push(tool("Pan", M::Mode(true), e.pan, side));
    // CC-51.01 / CC-33. Only named v2 projects own a durable journal.
    for (name, action) in [("Undo", M::Undo), ("Redo", M::Redo)] {
        let id = if name == "Undo" { "undo" } else { "redo" };
        if e.session.project.is_some() && !e.busy {
            items = items.push(locate!(e, id, tool(name, action, false, side)));
        } else {
            let icon = (side * 0.60).min(23.);
            items = items.push(locate!(e, id,
                tooltip(
                    button(
                        container(glyph(name).width(icon).height(icon).opacity(0.4_f32))
                            .center_x(Fill)
                            .center_y(Fill),
                    )
                    .width(side)
                    .height(side)
                    .padding(0)
                    .style(|t, s| style(t, 0, s)),
                    text(if e.busy {
                        "Waiting for file operation"
                    } else {
                        "Open a project to use history"
                    })
                    .size(12),
                    tooltip::Position::Bottom,
                )
                .style(quiet)));
        }
    }
    items = items.push(horizontal_space());
    if width < 690. || e.panel == P::Hidden {
        items = items.push(tool("Tools", M::Show(P::Tools), false, side));
    }
    items = items.push(locate!(e, "settings", tool(
        "Settings",
        M::Performance(Perf::Open),
        e.perf.open,
        side,
    ))).push(tool(
        if e.fullscreen_titlebar.active { "Exit full screen" } else { "Full screen" },
        M::EditorFullscreen,
        false,
        side,
    ));
    items = if narrow {
        items
            .push(locate!(e, "record", tool("Record", M::Show(P::Record), false, side)))
            .push(locate!(e, "export", tool("Export", M::Show(P::Export), true, side)))
    } else {
        items
            .push(locate!(e, "record", act("Record", "Record", M::Show(P::Record), 1)))
            .push(locate!(e, "export", act("Export", "Export", M::Show(P::Export), 2)))
    };
    container(items)
        .padding([0., inset])
        .center_y(h)
        .width(Fill)
        .style(panel)
        .into()
}
fn rail(e: &Editor, width: f32, h: f32) -> El<'static> {
    // CC-51.03. Only the gaps flex. Additional tools scroll at full size.
    let count = RAIL.len() as f32;
    let side = 46.;
    let visible = ((h - 14. + 4.) / (side + 4.)).floor().clamp(1., count);
    let gap = ((h - 14. - side * visible) / (visible - 1.).max(1.)).max(4.);
    let mut list = w::Column::new().align_x(Center).width(Fill).spacing(gap);
    for (i, id) in RAIL.iter().enumerate() {
        list = list.push(tool(id, M::Rail(i), i == e.rail, side));
    }
    container(scrollable(list).height(Fill).direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(3).scroller_width(3))))
        .width(width)
        .height(Fill)
        .padding([7, 0])
        .style(panel)
        .into()
}
/// CC-35 / CC-51 / CC-84. Never insert fake source clips or duration labels.
fn assets<'a>(e: &'a Editor, width: f32, height: f32, drawer: bool) -> El<'a> {
    use super::MediaPopup as Pop;
    use iced::advanced::{
        Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer,
        widget::{Operation, Tree, operation::Focusable, tree},
    };

    const LINE: Color = iced::color!(0x294858);
    const DOCK: Color = iced::color!(0x102537);
    const MENU: Color = iced::color!(0x193547);
    // The hit target overlays the thumbnail without changing row measurements.
    #[derive(Default)]
    struct Focus {
        active: bool,
        touch: bool,
    }
    impl Focusable for Focus {
        fn is_focused(&self) -> bool {
            self.active
        }
        fn focus(&mut self) {
            self.active = true
        }
        fn unfocus(&mut self) {
            self.active = false
        }
    }
    struct Key {
        action: M,
        menu: Option<M>,
        selected: bool,
        load: Option<M>,
    }
    impl Widget<M, Theme, Renderer> for Key {
        fn tag(&self) -> tree::Tag {
            tree::Tag::of::<Focus>()
        }
        fn state(&self) -> tree::State {
            tree::State::new(Focus::default())
        }
        fn size(&self) -> Size<iced::Length> {
            Size::new(Fill, Fill)
        }
        fn layout(&self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
            layout::Node::new(limits.max())
        }
        fn operate(&self, tree: &mut Tree, _: Layout<'_>, _: &Renderer, op: &mut dyn Operation) {
            op.focusable(tree.state.downcast_mut::<Focus>(), None);
        }
        fn on_event(
            &mut self,
            tree: &mut Tree,
            event: iced::Event,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            _: &Renderer,
            _: &mut dyn Clipboard,
            shell: &mut Shell<'_, M>,
            viewport: &Rectangle,
        ) -> iced::event::Status {
            use iced::{
                event::Status::*,
                keyboard::{Event as Keys, Key::Named, key::Named::*},
            };
            let state = tree.state.downcast_mut::<Focus>();
            let b = layout.bounds();
            match event {
                iced::Event::Window(iced::window::Event::RedrawRequested(_)) => {
                    if let Some(msg) = self.load.take() {
                        shell.publish(msg);
                    }
                }
                iced::Event::Keyboard(Keys::KeyPressed {
                    key: Named(key @ (Enter | Space | ContextMenu)),
                    modifiers,
                    ..
                }) if state.active && b.intersects(viewport) => {
                    let options = key == ContextMenu || modifiers.shift();
                    shell.publish(
                        if options {
                            self.menu.as_ref().unwrap_or(&self.action)
                        } else {
                            &self.action
                        }
                        .clone(),
                    );
                    return Captured;
                }
                iced::Event::Touch(iced::touch::Event::FingerPressed { .. })
                | iced::Event::Mouse(mouse::Event::ButtonPressed(_)) => {
                    let pos = match event {
                        iced::Event::Touch(iced::touch::Event::FingerPressed { position, .. }) => {
                            state.touch = true;
                            Some(position)
                        }
                        _ => cursor.position(),
                    };
                    if let Some(msg) = &self.menu
                        && pos.is_some_and(|p| {
                            b.contains(p)
                                && viewport.contains(p)
                                && (p.x > b.x + b.width - 36. && p.y < b.y + 36.
                                    || matches!(
                                        event,
                                        iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right))
                                    ))
                        })
                    {
                        shell.publish(msg.clone());
                        return Captured;
                    }
                }
                _ => (),
            }
            Ignored
        }
        fn draw(
            &self,
            tree: &Tree,
            r: &mut Renderer,
            t: &Theme,
            _: &renderer::Style,
            layout: Layout<'_>,
            cursor: mouse::Cursor,
            viewport: &Rectangle,
        ) {
            let b = layout.bounds();
            let state = tree.state.downcast_ref::<Focus>();
            let hover = cursor.is_over(b) && cursor.is_over(*viewport);
            let accent = tone(t, CYAN);
            if state.active || self.selected || self.menu.is_some() && hover {
                r.fill_quad(
                    renderer::Quad {
                        bounds: b,
                        border: Border::default()
                            .rounded(6.)
                            .width(2.)
                            .color(if state.active || self.selected {
                                accent
                            } else {
                                accent.scale_alpha(0.6)
                            }),
                        ..Default::default()
                    },
                    Color::TRANSPARENT,
                );
            }
            if self.menu.is_some() && (state.active || state.touch || hover || self.selected) {
                let p = Point::new(b.x + b.width - 33., b.y + 5.);
                r.fill_quad(
                    renderer::Quad {
                        bounds: Rectangle::new(p, Size::new(28., 27.)),
                        border: Border::default().rounded(6.).width(1.).color(LINE),
                        ..Default::default()
                    },
                    MENU,
                );
                for dx in [7., 12.5, 18.] {
                    r.fill_quad(
                        renderer::Quad {
                            bounds: Rectangle::new(Point::new(p.x + dx, p.y + 12.), Size::new(3., 3.)),
                            border: Border::default().rounded(2.),
                            ..Default::default()
                        },
                        Color::WHITE,
                    );
                }
            }
        }
    }
    let dependencies = (
        (
            e.media_revision,
            e.session.project,
            std::sync::Arc::as_ptr(&e.session.items),
        ),
        e.session.selected,
        e.library,
        std::sync::Arc::as_ptr(&e.library_cards),
        e.library_note.as_str(),
        e.search.as_str(),
        width.to_bits(),
        height.to_bits(),
        std::sync::Arc::as_ptr(&e.perf.covers),
        (
            e.media_row / 128,
            e.browser.popup,
            e.browser.selected,
            e.appearance.active.language,
            e.browser.collapsed,
            e.browser.generation,
            e.modal.reduced,
            e.browser.background,
            e.browser.properties,
            drawer,
            e.rail,
            (
                e.first_edit_help,
                e.busy,
                e.auto_save_pending,
                e.viewer.range,
                e.first_undo_hint,
                e.import_progress.is_some(),
                e.spotlight.is_some(),
            ),
        ),
    );
    w::lazy(dependencies,move |_| ->El<'static>{
    let control=|base:El<'static>,action:M,menu:Option<M>,selected,load|->El<'static>{
        stack![button(base).padding(0).on_press(action.clone()).style(|t,s|button::Style{
            text_color:tone(t,INK),border:Border::default().rounded(6.),
            background:matches!(s,button::Status::Hovered|button::Status::Pressed).then_some(tone(t,CYAN).scale_alpha(0.08).into()),
            ..Default::default()
        }),Element::new(Key{action,menu,selected,load})].into()
    };
    let margin=if width>=380.{17.}else if width>=300.{13.}else{9.};
    let inner=width-2.*margin;
    let top=34.+12.+38.+12.+36.+12.;
    let revision=e.media_revision;
    let popup=e.browser.popup.filter(|p|p.1==revision).map(|p|p.0);
    let close=M::MediaPopupOpen(None);
    let open=|p|M::MediaPopupOpen(Some(p));
    let button_text=|label:&'static str,msg:M|->El<'static>{
        control(container(text(label).size(13)).padding([0,10]).width(Fill).center_y(35).into(),msg,None,false,None)
    };
    let pop_style=|t:&Theme|container::Style{shadow:iced::Shadow{color:Color::BLACK.scale_alpha(0.42),
        offset:iced::Vector::new(0.,5.),blur_radius:15.},..surface(t,MENU,LINE,8.,1.,false)};
    let heading= row![text("Media").size(17).font(iced::Font{weight:iced::font::Weight::Bold,..Default::default()}),horizontal_space(),
        control(container(row![text("+").size(16),text("Add").size(14),svg(svg::Handle::from_memory(br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12"><path d="M2 4L6 8L10 4" stroke="white" fill="none" stroke-width="1.5"/></svg>"#.as_slice())).width(12).height(12)].spacing(6).align_y(Center)).center_x(80).center_y(34).style(|t|surface(t,MENU,tone(t,CYAN),6.,1.,false)).into(),open(Pop::Add),None,false,None),
        control(container(text("•••").size(11)).center_x(30).center_y(32).into(),open(Pop::Options),None,false,None)]
        .spacing(4).align_y(Center).push_maybe(drawer.then(||tool("Close",M::ToggleMedia,false,24.)));
    let tab=|label:&'static str,library| {
        let active=e.library==library;
        control(column![container(text(label).size(14)).center_y(36).style(move |t|container::Style::default().color(tone(t,if active{INK}else{SUB}))),
            container(Space::with_height(2)).width(Fill).style(move |t|container::Style::default().background(if active{tone(t,CYAN)}else{LINE}))]
            .width(if library{48.}else{50.}).into(),M::Library(library),None,false,None)
    };
    let tabs=stack![container(container(Space::with_height(1)).width(Fill).style(|_|container::Style::default().background(LINE))).align_bottom(38).width(Fill),
        row![tab("Project",false),tab("Library",true)].spacing(20)];
        let search = text_input("Search media", &e.search)
        .id("media-search")
        .on_input(M::Search)
        .size(13)
        .padding(iced::Padding::new(8.).left(34.))
        .style(|t, s| w::text_input::Style {
            background: if mono(t) {
                Color::BLACK
            } else {
                iced::color!(0x081b2b)
            }
            .into(),
            border: Border::default().rounded(6).width(if matches!(s,w::text_input::Status::Focused) {2.} else {1.}).color(
                if matches!(s, w::text_input::Status::Focused) {
                    tone(t, CYAN)
                } else if t.palette().primary == RED {
                    RED_EDGE
                } else if mono(t) {
                    EDGE
                } else {
                    LINE
                },
            ),
            icon: tone(t, SUB),
            placeholder: tone(t, SUB),
            value: tone(t, INK),
            selection: if t.palette().primary == RED {
                RED_EDGE
            } else if mono(t) {
                iced::color!(0x414141)
            } else {
                iced::color!(0x2159b9)
            },
        });

    let search=stack![container(search).height(36),container(glyph("Search").width(16).height(16)).padding([0,10]).center_y(36)];
    let mut body=column![heading,tabs,locate!(e,"search",search)].spacing(12);
    let guide=e.first_edit_help && !e.library && e.rail==0 && e.search.is_empty();
            use creator_contracts::{TaskContext,domain::AssetLibrary};
        let owner = e.session.project;
        let ctx = TaskContext { project: owner.map(|p| p.0), revision: owner.map(|p| p.1), ..Default::default() };
        let mut tiles = w::Column::new().width(Fill);
        let hits = creator_ui::cc_051::search_asset_browser(&ctx, owner,
            if e.library { AssetLibrary::Local } else { AssetLibrary::Project }, &e.search,
            e.session.items.iter().map(|a| (a.name().into(), a.format.as_str())),
            e.library_cards.iter().map(|a| (a.title.as_str().into(),
                a.summary.as_ref().map_or("", |m| m.0.as_str()))));
        let hits=hits.unwrap_or_default();
        let sources: std::collections::HashMap<_, _> = e.session.items.iter()
            .enumerate().rev().filter_map(|(i, a)| a.source_id.or_else(|| a.identity.map(|s|s.0)).map(|id| (id, i))).collect();
        // CC-51. Preserve search order within each group. Headers participate
        // in the same virtual list so jumping between groups never loses a row.
        let placed:std::collections::HashSet<_>=e.session.splices.iter().flat_map(|v|v.iter()).map(|p|p.source).collect();
        let mut groups:[Vec<usize>;4]=Default::default();
        for index in hits {
            let kind=if e.library { e.library_cards[index].summary.as_ref().map(|m|(m.0.as_str(),m.2)) }
                else {let a=&e.session.items[index]; Some((a.format.as_str(),a.width))};
            let group=match kind {
                Some((format,_)) if creator_probe::is_still(format)=>1,
                Some((_,w)) if w>0=>0,
                Some((format,_)) if !format.is_empty()=>2,
                _=>3,
            };
            groups[group].push(index);
        }

    let mut menu=Vec::new();
    let menu_w=inner.min(190.);
    let mut menu_x=inner-menu_w;
    let mut menu_y=38.;
    let mut preview:Option<El<'static>>=None;
    let missing=e.session.items.iter().position(|a|a.unavailable.is_some());
    match popup {
        Some(Pop::Add)=>{
            menu_x=(inner-menu_w-34.).max(0.);
            menu.push(button_text("Import files…",M::Import(None)));
            menu.push(control(container(column![text("Record…").size(13),hint("Available in the editor")]).padding([0,10]).width(Fill).center_y(44).into(),M::Show(P::Record),None,false,None));
            match e.rail {
                4=>menu.push(button_text("Add graphic",M::Upload("image"))),
                5=>menu.push(button_text("Insert clip",M::Show(P::Action("Insert clip","CC-85")))),
                6=>menu.push(button_text("Add sound",M::Upload("audio"))),
                _=>(),
            };
            if missing.is_some(){menu.push(button_text("Locate missing media…",open(Pop::Locate)));}
        }
        Some(Pop::Locate)=>{
            if let Some(i)=missing {
                menu.push(button_text("Locate file…",M::Select(e.session.selected.filter(|&k|e.session.items.get(k).is_some_and(|a|a.unavailable.is_some())).unwrap_or(i))));
            menu.push(button_text("Search folder…",M::RelinkFolder));
            }
        }
        Some(Pop::Options)=>{
            menu.push(button_text("Collapse groups",M::MediaGroup(None,true)));
            menu.push(button_text("Expand groups",M::MediaGroup(None,false)));
            if e.library && e.session.project.is_some(){
                menu.push(button_text("Refresh library",M::LibraryRefresh(false)));
            menu.push(button_text("Add selected",M::LibraryRefresh(true)));
            }
        }
        _=>()
    }
    // Same neutral squares for both views. Composite source alpha at draw time.
    static CHECKS:std::sync::OnceLock<w::image::Handle>=std::sync::OnceLock::new();
    let picture=|handle:Option<w::image::Handle>,icon:&'static str,background:u8,pw:f32,ph:f32|->El<'static>{
        let base:El<'static>=if background==0 {
            // Fit the texture inside its tile. An oversized, cropped image
            // creates a second clip layer outside the scroll viewport.
            static LARGE:std::sync::OnceLock<w::image::Handle>=std::sync::OnceLock::new();
            let (slot,w,h)=if pw>260.{(&LARGE,384,216)}else{(&CHECKS,176,96)};
            let checks=slot.get_or_init(||{
                let pixels=(0..w*h).flat_map(|n|if ((n%w)/8+n/w/8)%2==0{[33,55,68,255]}else{[37,61,77,255]}).collect::<Vec<u8>>();
                w::image::Handle::from_rgba(w,h,pixels)
            });
            w::image(checks.clone()).width(pw).height(ph).content_fit(iced::ContentFit::Fill)
                .filter_method(w::image::FilterMethod::Nearest).into()
        }else{
            container(Space::new(pw,ph)).style(move |_|face(if background==1{iced::color!(0xe9eff2)}else{iced::color!(0x071622)},LINE,6.,0.)).into()
        };
        let image:El<'static>=if let Some(handle)=handle {
            w::image(handle).width(pw).height(ph).content_fit(iced::ContentFit::Contain).into()
        }else{container(glyph(icon).width(28).height(28)).center_x(pw).center_y(ph).into()};
        stack![base,image,container(Space::new(pw,ph)).style(|_|face(Color::TRANSPARENT,LINE,6.,1.))].into()
    };
    let mut y=0.;
    let count=groups.iter().map(Vec::len).sum::<usize>();
    if count==0 && e.search.is_empty() {
        tiles=tiles.push(hint(if e.library{"No library assets"}else{"Drop media here"}));
    }
    let viewport=(height-top-2.*margin).max(1.);
    // Reuse this overscanned window between boundaries, including fractional scrolls.
    let scroll=(e.media_row / 128 * 128) as f32;
    let mut preload=0;
    let mut issued=e.browser.loading.is_some();
    for (g,indices) in groups.iter().enumerate(){
        if indices.is_empty() && !(count==0 && !e.search.is_empty() && g==1){continue;}
        let collapsed=e.search.is_empty() && e.browser.collapsed[e.library as usize][g];
        let arrow=svg::Handle::from_memory(if collapsed{br#"<svg width="14" height="14" xmlns="http://www.w3.org/2000/svg"><path d="M5 3L9 7L5 11" stroke="white" fill="none" stroke-width="1.5"/></svg>"#.as_slice()}
            else{br#"<svg width="14" height="14" xmlns="http://www.w3.org/2000/svg"><path d="M3 5L7 9L11 5" stroke="white" fill="none" stroke-width="1.5"/></svg>"#.as_slice()});
        let header=row![svg(arrow).width(14).height(14),text(["Videos","Images","Audio","Other"][g]).size(14),hint(indices.len().to_string())].spacing(7).align_y(Center);
        tiles=tiles.push(control(container(header).width(Fill).center_y(32).into(),M::MediaGroup(Some(g),!collapsed),None,false,None));
        y+=32.;
        if indices.is_empty(){tiles=tiles.push(container(hint("No matching media.")).center_y(52));continue;}
        if collapsed{continue;}
        let cols=if g==1 && inner>=250.{2}else{1};
        let cw=(inner-10.*(cols-1) as f32)/cols as f32;
        let ph=if g==1{(cw/1.8).round()}else{56.};
        let stride=ph+if g==1{36.}else{16.};
        let rows=indices.len().div_ceil(cols);
        let first=(((scroll-y-viewport)/stride).floor() as usize).min(rows);
        let end=(((scroll-y+2.*viewport+128.)/stride).ceil() as usize).min(rows).max(first);
        tiles=tiles.push(Space::with_height(first as f32*stride));
        for n in first..end {
            let mut line=w::Row::new().spacing(10).height(stride);
            for (col,&index) in indices[n*cols..((n+1)*cols).min(indices.len())].iter().enumerate(){
                                let local = e.library.then(|| &e.library_cards[index]);
                let selected = local.map_or(Some(index), |c| sources.get(&c.source_id).copied());
                let asset = selected.map(|i| &e.session.items[i]);
                let (name, metadata, state, id) = if let Some(c) = local {
                    (c.title.clone(), c.summary.clone(), c.state, Some(c.source_id))
                } else {
                    let a = &e.session.items[index];
                    let status = a.unavailable.unwrap_or_else(|| {
                        if a.format.is_empty() || (a.width == 0 && a.streams.is_empty()) { "Unsupported" }
                        else if !a.inspected { "Verify" }
                        else if a.source_id.is_some_and(|id|placed.contains(&id)) { "On timeline" }
                        else { "Ready" }
                    });
                    (a.name(), Some((a.format.clone(),a.duration_ms,a.width)), status, a.source_id.or_else(|| a.identity.map(|s|s.0)))
                };
                let still = metadata.as_ref().is_some_and(|m| creator_probe::is_still(&m.0));
                let icon = if still { "Background" } else if metadata.as_ref().is_some_and(|m| m.2 > 0) { "Video" } else { "Audio" };
                let caption = if still { "Still".to_owned() } else { metadata.as_ref().map_or("—".to_owned(), |m| clock(m.1)) };
                let on_timeline=id.is_some_and(|id|placed.contains(&id)) ||
                    (e.session.splices.is_none() && selected.is_some() && e.session.items.len()==1);
                let status=if asset.is_some_and(|a|a.unavailable.is_some()){"Relink"}else{state};
                let format=metadata.as_ref().map_or_else(String::new,|m|m.0.to_uppercase());
                let dimensions=asset.filter(|a|a.width>0 && a.height>0)
                    .map(|a|format!("{} × {}",a.width,a.height))
                    .or_else(||asset.and_then(|a|a.streams.iter().find(|s|s.sample_rate>0))
                        .map(|s|format!("{} Hz",s.sample_rate))).unwrap_or_default();

                let active=e.browser.selected==Some((e.library,index,revision));
                let key=asset.and_then(|a|a.identity.map(|v|v.0)).or(id);
                let cached=key.and_then(|k|e.browser.thumbs.iter().find(|entry|entry.0==k));
                let pictures=cached.and_then(|entry|entry.1.as_ref());
                let cover=pictures.map(|pair|pair.0.clone()).or_else(||
                    id.and_then(|k|e.perf.covers.get(&k)).or_else(||key.and_then(|k|e.perf.covers.get(&k))).cloned());
                let eligible=still || g==0;
                if eligible {preload+=1;}
                let load=selected.filter(|_|!issued && eligible && preload<=40 && cached.is_none() && cover.is_none()
                    && asset.is_some_and(|a|a.inspected && a.width>0 && a.height>0 && a.unavailable.is_none() && a.identity.is_some()
                        && (e.session.project.is_none() || e.session.approved.get(&a.path)==a.identity.as_ref())))
                    .map(|i|M::MediaThumbnail(i,revision));
                issued |= load.is_some();
                let card=Some(Pop::Card(index));
                if active && popup==Some(Pop::Options) && let Some(i)=selected {
                    if on_timeline {menu.push(button_text("Show in timeline",M::Select(i)));}
                    if !e.library {menu.push(button_text("Delete",M::DeleteMedia(i,revision)));}
                }
                if popup==card {
                    menu_x=(col as f32*(cw+10.)+cw-menu_w-4.).max(0.);
                    menu_y=top+y+n as f32*stride-e.media_row as f32+37.;
                    menu.push(button_text("Preview",open(Pop::Preview(index))));
                    if e.library && state=="Available" {
                        menu.push(button_text("Add to timeline",M::MediaCheckout(index,revision)));
                    }
                    if let Some(i)=selected {
                        if on_timeline{
                            menu.push(button_text("Remove from timeline",M::MediaPlacement(i,revision,true)));

                        }else if !e.library && status!="Unsupported" && status!="Relink"{
                            menu.push(button_text("Add to timeline",M::MediaPlacement(i,revision,false)));
                        }
                        if status=="Relink"{menu.push(button_text("Locate file…",M::Select(i)));}

                    }
                }
                if popup==Some(Pop::Preview(index)){
                                    let star = if local.is_some_and(|c| c.favorite) { " · Favorite" } else { "" };
                // CC-51 / CC-84. Baked pixels cannot be independently selected.
                let mut detail = format!("{name} · {caption} · {}{}", translate(state), translate(star));
                if let Some(a) = asset {
                    if a.width > 0 && !still {
                        detail.push('\n');
                        detail.push_str(&translate("Flattened video · embedded camera and cursor are part of the picture"));
                    }
                    for stream in &a.streams {
                        detail.push_str(&format!("\n#{} · {}", stream.index, stream.codec));
                        if stream.kind == "video" {
                            detail.push_str(&format!(" · {}×{}", stream.width, stream.height));
                            if stream.frame_rate_num > 0 && stream.frame_rate_den > 0 {
                                detail.push_str(&format!(" · {:.3} fps", stream.frame_rate_num as f64 / stream.frame_rate_den as f64));
                            }
                            if stream.rotation != 0 { detail.push_str(&format!(" · {}°", stream.rotation)); }
                            if stream.alpha { detail.push_str(match stream.premultiplied {
                                Some(true) => " · Premultiplied alpha",
                                Some(false) => " · Straight alpha",
                                None => " · Alpha",
                            }); }
                        } else if stream.sample_rate != 0 {
                            detail.push_str(&format!(" · {} Hz · {} ch", stream.sample_rate, stream.channels));
                        }
                    }
                }

                    if let Some(path)=asset.map(|a|&a.path).or_else(||local.map(|a|&a.path)){detail.push_str(&format!("\n{}",path.display()));}
                    let pw=inner-24.;
                    let ph=(pw*2./3.).min((height-2.*margin-125.).max(60.));
                    let summary=if dimensions.is_empty(){format.clone()}else{format!("{dimensions} · {}",if asset.is_some_and(|a|a.streams.iter().any(|s|s.alpha)){"RGBA"}else{&format})};
                    let mut content=column![row![container(w::text(name.clone()).shaping(Shaping::Advanced).size(13).wrapping(w::text::Wrapping::None)).width(Fill).clip(true),
                        control(container(text("×").size(20)).center_x(30).center_y(30).into(),close.clone(),None,false,None)].align_y(Center),
                        picture(pictures.map(|pair|pair.1.clone()).or_else(||cover.clone()),icon,if still{e.browser.background}else{2},pw,ph)].spacing(10);
                    let mut footer=row![control(container(hint(summary)).center_y(32).width(Fill).into(),M::MediaProperties,None,false,load.clone())].align_y(Center);
                    if still {
                        footer=footer.push(control(container(text("Background").size(12)).padding([0,9]).center_y(32).style(|t|surface(t,MENU,LINE,6.,1.,true)).into(),M::MediaBackground,None,false,None));
                    }
                    content=content.push(footer);
                    if e.browser.properties{content=content.push(w::text(detail).shaping(Shaping::Advanced).size(12));}
                    preview=Some(container(content).padding(12).width(inner).style(move |t|container::Style{background:Some(if mono(t){Color::BLACK}else{DOCK}.into()),..pop_style(t)}).into());
                }
                let stem=std::path::Path::new(&name).file_stem().and_then(|s|s.to_str()).unwrap_or(&name);
                let mut label=if let Some((number,title))=stem.split_once('_') && number.len()==2 && number.bytes().all(|v|v.is_ascii_digit()){
                    let title=title.replace("_percent","%").replace('_'," · ");
                    let mut chars=title.chars();
                    chars.next().map(|v|format!("{}{}",v.to_uppercase(),chars.as_str())).unwrap_or_default()
                }else{name.clone()};
                let poster_width=(cw*0.35).min(100.);
                let limit=((if still{cw}else{cw-poster_width-13.})/7.).max(8.) as usize;
                if label.chars().count()>limit {
                    let tail=label.chars().count()-limit/2;
                    label=format!("{}…{}",label.chars().take(limit/2-1).collect::<String>(),label.chars().skip(tail).collect::<String>());
                }
                let label=w::text(label).size(13).shaping(Shaping::Advanced).wrapping(w::text::Wrapping::None);
                let mut caption_label=None;
                let base:El<'static>=if still{
                    let mut thumb=stack![picture(cover,icon,0,cw,ph)];
                    if on_timeline{
                        thumb=thumb.push(container(container(text("Used").size(11)).padding([2,5]).style(|t|surface(t,DOCK,LINE,4.,0.,false))).padding(5).align_bottom(ph).width(cw));
                    }
                    caption_label=Some(label);thumb.into()
                }else{
                    let mut info=column![label,hint(if on_timeline{format!("{caption} · {}",translate("Used"))}else{caption})].spacing(3);
                    if status=="Relink" || status=="Unsupported" || state.contains("Missing"){info=info.push(hint(status));}
                    else if g==0 && cover.is_some() {info=info.push(hint("Poster preview"));}
                    row![picture(cover,icon,2,poster_width,ph),info].spacing(11).align_y(Center).width(cw).height(ph).into()
                };
                let item=control(base,M::MediaChoose(index),Some(open(Pop::Card(index))),active,load);
                let mut tile=column![item].width(cw).spacing(5);
                if let Some(label)=caption_label {tile=tile.push(container(label).width(cw).clip(true));}
                line=line.push(tile);
            }
            tiles=tiles.push(line);
        }
        tiles=tiles.push(Space::with_height((rows-end) as f32*stride));
        y+=rows as f32*stride;
    }
    tiles=tiles.push(container(Space::with_height(1)).width(Fill).style(|_|container::Style::default().background(LINE)))
        .push(container(hint(format!("{count} {}",translate(if count==1{"asset"}else{"assets"})))).padding([10,0]));
        if guide {
        use creator_ui::cc_061::{GuideContext, suggest_next_edit};
        let asset = loaded(e).filter(|asset| asset.inspected && asset.unavailable.is_none());
        let ready = e.viewer.duration.is_some_and(|duration| duration > 0)
            && (e.viewer.sequence || asset.is_some());
        let range = e.viewer.range.filter(|&(a,b,_)| ready
            && e.viewer.selection_revision == Some(e.media_revision)
            && a >= 0 && b > a && b <= e.viewer.duration.unwrap_or(0));
        let state = GuideContext::Editor {
            has_media: !e.session.items.is_empty(),
            ready,
            video: e.viewer.sequence || asset.is_some_and(|a| a.width > 0),
            range_mask: range.map(|r| r.2),
            whole: range.is_some_and(|(a,b,mask)| a == 0 && Some(b) == e.viewer.duration && mask == 7),
            first_edit: e.first_undo_hint,
        };
        if let Ok(note) = suggest_next_edit(&Default::default(), state, None) {
            let mut help = column![hint(note.message_key)].spacing(4);
            if range.is_some() {
                help = help.push(pill("Preview selection", M::PreviewSelection, 1)
                    .on_press_maybe((!e.busy).then_some(M::PreviewSelection)).width(Fill));
            } else if e.session.items.is_empty() {
                help = help.push(pill("Try the sample", M::Intent(Intent::Sample), 1)
                    .on_press_maybe((!e.busy).then_some(M::Intent(Intent::Sample))).width(Fill));
            }
            tiles = tiles.push(help.push(pill("Dismiss tips", M::DismissFirstEdit, 0)
                .on_press_maybe((!e.auto_save_pending).then_some(M::DismissFirstEdit)).width(Fill)));
        }
    }
    if e.import_progress.is_some() {
        tiles = tiles.push(hint("Importing…"));
    }
    if e.library && e.session.project.is_some() && !e.library_note.is_empty() {
        tiles = tiles.push(hint(e.library_note.clone()));
    }

    body=body.push(scroll_area(tiles).id(scrollable::Id::new("asset-cards")).on_scroll(|v| M::MediaScroll(v.absolute_offset().y as usize)).height(Fill));
    let panel:El<'static>=container(body).width(width).height(Fill).padding(margin)
        .style(|t|surface(t,DOCK,LINE,12.,1.,false)).into();
    let mut layers=stack![if popup.is_some(){modal_card::inert(panel,e.browser.backdrop.is_none())}else{modal_card::card(panel,1.)}];
    if let Some(kind)=popup {
        let is_preview=matches!(kind,Pop::Preview(_));
        if is_preview && let Some(image)=&e.browser.backdrop {
            layers=layers.push(w::image(image.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Fill));
        }
        layers=layers.push(w::mouse_area(container(Space::new(Fill,Fill)).style(move |_|face(
            if is_preview{iced::color!(0x071625).scale_alpha(0.68)}else{Color::TRANSPARENT},Color::TRANSPARENT,12.,0.))).on_press(close));
        let (content,mx,my)=if let Some(preview)=preview{
            (preview,0.,63.)
        }else{
            let menu_h=menu.len() as f32*35.+10.;
            (container(w::Column::with_children(menu).width(Fill).padding(5)).style(pop_style).width(menu_w).into(),menu_x,menu_y.min(height-2.*margin-menu_h).max(0.))
        };
        let pad=iced::Padding::new(margin).top((margin+my).min((height-2.*margin-inner*2./3.-95.).max(margin)).max(if is_preview{margin}else{my+margin})).left(margin+mx);
        layers=layers.push(container(opaque(scroll_area(content).width(if is_preview{inner}else{menu_w}).height(iced::Length::Shrink))).padding(pad));
    }
    container(layers).id(container::Id::new("media-browser")).into()
    }).into()
}
fn clock(n: u64) -> String {
    let secs = n / 1000;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}
/// CC-50.01–02, CC-52. Keep the empty viewer's SVG outside the media composition.
fn viewer(e: &Editor, width: f32, height: f32) -> El<'static> {
    if e.recorder.commands.is_some() && e.recorder.check != Some(creator_ipc::capture::Check::Narration) {
        let content: El = if let Some(image) = &e.recorder.image {
            w::image(image.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Contain).into()
        } else {
            let label = match &e.recorder.status {
                Some(creator_ipc::capture::Update::Waiting(_)) => "Waiting for sources…",
                Some(creator_ipc::capture::Update::Finalizing) => "Saving your recording…",
                _ => "Preparing preview…",
            };
            hint(label).into()
        };
        return container(content).padding(12).center_x(width).center_y(height).style(quiet).into();
    }
    let inset = (width.min(height) * 0.029).clamp(7., 16.);
    let inner_width = (width - 2. * inset).max(1.);
    let selected = loaded(e);
    let view = &e.viewer;
    // CC-50.01 / CC-52.04–05. A saved reference is never a live grant. The
    // representative still is for an untouched input only. Do not resurrect
    // it after seeking, losing media, reaching the endpoint or pausing.
    let active = selected.filter(|a| a.inspected && a.unavailable.is_none());
    let video = active.filter(|a| !view.closed && (view.sequence || a.width > 0 && a.height > 0));
    let duration = active.map_or(0, |a| {
        if let Some(t) = view.duration {
            return t;
        }
        i64::try_from(a.duration_ms)
            .unwrap_or(i64::MAX)
            .saturating_mul(48)
    });
    let end = if view.end > 0 {
        view.end.min(duration)
    } else {
        duration
    };
    let start = view.start.clamp(0, end);
    let cursor = view.position.clamp(start, end);
    let bounded = start > 0 || end < duration;
    let stamp = |tick: i64| {
        let ms = tick / 48;
        format!("{:02}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
    };
    let handle = view.picture.as_ref().or_else(|| {
        if !view.closed && !view.sequence && view.generation == 0 && view.status.is_none() && !view.playing {
            e.perf.result.as_ref()?.cover.as_ref()
        } else {
            None
        }
    });
    // CC-52.04. A finished path or playing review releases the picture.
    let camera_open = matches!(e.panel, P::Action(_, "CC-92"));
    let picking = camera_open && !e.pan && view.aiming
        && !view.playing && view.owner.is_none() && view.status.is_none()
        && video.is_some() && handle.is_some();
    let center: El = match (video, handle) {
        (None, _) => art(w::image(WORDMARK.clone())
            .width(inner_width * 0.60)
            .height((inner_width * 0.60 * 156. / 2488.).max(32.))
            .content_fit(iced::ContentFit::Contain)),
        (Some(_), None) if view.sequence && view.status == Some("Video gap") =>
            container(Space::new(Fill, Fill)).style(|_| container::Style::default().background(Color::BLACK)).into(),
        (Some(_), None) if view.status.is_some_and(|s| s.starts_with("Missing")) =>
            hint("Reconnect the original file to resume playback.").into(),
        (Some(a), None) => column![
            glyph("Video").width(36).height(36),
            text(if view.sequence {"Timeline".to_string()} else {short(&a.name(), (inner_width / 13.).min(50.) as usize)}).size(15),
            hint(if view.sequence {"Preparing preview".into()} else {format!("{}   ·   {} × {}", a.format, a.width, a.height)})
        ]
        .align_x(Center)
        .spacing(8)
        .into(),
        (Some(_), Some(handle)) => {
            // CC-40.03 / CC-52.03. The upper layer of a Stack clips at the
            // viewport. Expand the inner image symmetrically in logical pixels
            // without copying, resampling or altering the source frame.
            let (zoom, pan) = (view.zoom.max(1.), view.pan);
            let image: El = {
                let handle = handle.clone();
                w::responsive(move |size| {
                    let source = match &handle {
                        w::image::Handle::Rgba { width, height, .. } => {
                            Size::new(*width as f32, *height as f32)
                        }
                        _ => size,
                    };
                    let fitted = iced::ContentFit::Contain.fit(source, size);
                    let half_x = size.width * (zoom - 1.) * 0.5;
                    let half_y = size.height * (zoom - 1.) * 0.5;
                    let max_x = ((zoom * fitted.width - size.width) * 0.5).max(0.);
                    let max_y = ((zoom * fitted.height - size.height) * 0.5).max(0.);
                    let x = pan.x.clamp(-max_x, max_x);
                    let y = pan.y.clamp(-max_y, max_y);
                    let inset = iced::Padding {
                        top: -half_y + y,
                        bottom: -half_y - y,
                        left: -half_x + x,
                        right: -half_x - x,
                    };
                    // CC-48 / CC-52. Only shade the perimeter. The software
                    // renderer allocates a blur buffer for each shadow's bounds.
                    let edge = |width, height| {
                        container(Space::new(width, height)).style(|_| {
                            container::Style::default().shadow(iced::Shadow {
                                color: Color::BLACK.scale_alpha(0.46),
                                offset: iced::Vector::new(0., 3.),
                                blur_radius: 10.,
                            })
                        })
                    };
                    let thin = iced::Length::Fixed(2.);
                    // A panned axis is already cropped to the viewport.
                    let mut sides = row![Space::new(Fill, Fill)];
                    if max_x == 0. {
                        sides = row![edge(thin, Fill), Space::new(Fill, Fill), edge(thin, Fill)];
                    }
                    let rim = if max_y == 0. {
                        column![edge(Fill, thin), sides, edge(Fill, thin)]
                    } else {
                        column![sides]
                    };
                    let backdrop = container(
                        rim.width((fitted.width * zoom).min(size.width))
                            .height((fitted.height * zoom).min(size.height)),
                    )
                    .center_x(Fill)
                    .center_y(Fill);
                    let pixels = container(
                        w::image(handle.clone())
                            .width(Fill)
                            .height(Fill)
                            .content_fit(iced::ContentFit::Contain),
                    )
                    .padding(inset)
                    .width(Fill)
                    .height(Fill);
                    stack![backdrop, pixels].into()
                })
                .into()
            };
            if picking {
                let source = match handle {
                    w::image::Handle::Rgba { width, height, .. } =>
                        Some(Size::new(*width as f32, *height as f32)),
                    _ => None,
                };
                let camera=view.camera.clone();
                let scan=view.scan_plan.clone();
                let captioned=view.sequence && !e.session.band.is_empty();
                let target = w::responsive(move |size| {
                    let fit=iced::ContentFit::Contain.fit(source.unwrap_or(size),size);
                    let offset=|extent:f32,fitted:f32,pan:f32| {
                        let room=(extent-fitted*zoom)*0.5;
                        room+pan.clamp(room.min(0.),(-room).max(0.))
                    };
                    let mut rect=Rectangle{x:offset(size.width,fit.width,pan.x),y:offset(size.height,fit.height,pan.y),
                        width:fit.width*zoom,height:fit.height*zoom};
                    if captioned {
                        rect.height*=17./18.;
                        rect.x+=rect.width/36.;
                        rect.width*=17./18.;
                    }
                    use creator_contracts::domain::{CameraMode,CameraShape};
                    let outline=camera.points.first().filter(|_|camera.mode==CameraMode::Focus
                        && camera.shape!=CameraShape::None).map(|p|{
                        let short=rect.width.min(rect.height);
                        let rectangle=camera.shape==CameraShape::Rectangle;
                        let width=f32::from(camera.size[0])*(if rectangle{rect.width}else{short})/10000.;
                        let height=if rectangle{f32::from(camera.size[1])*rect.height/10000.}else{width};
                        Rectangle{x:rect.x+rect.width*f32::from(p[0])/10000.-width*0.5,
                            y:rect.y+rect.height*f32::from(p[1])/10000.-height*0.5,width,height}
                    });
                    canvas(CameraGuide{camera:camera.clone(),rect,outline,scan:scan.clone()}).width(Fill).height(Fill).into()
                });
                stack![image,target].into()
            } else if e.pan && zoom > 1. {
                // Avoid sending motion events until a hand drag is armed.
                let hand = w::mouse_area(image)
                    .on_press(M::Hand(true))
                    .on_release(M::Hand(false))
                    .on_exit(M::Hand(false));
                if view.drag.is_some() {
                    hand.on_move(M::Pointer)
                        .interaction(mouse::Interaction::Grabbing)
                        .into()
                } else {
                    hand.interaction(mouse::Interaction::Grab).into()
                }
            } else {
                image
            }
        }
    };

    let mut stage = stack![container(center).center_x(Fill).center_y(Fill)];
    // CC-52 / CC-92 / CC-95. All direct picture tools share this gate.
    // Keep the transport available below the canvas throughout an edit.
    let mut editing = picking || view.canvas_move.is_some() || view.drag.is_some();
    let session=&e.session;
    let [w,h]=session.layouts_v1.size;
    let shape=if h==0{Size::new(16.,9.)}else{Size::new(w as f32,h as f32)};
    if view.sequence && !view.playing && !e.pan && !picking && !e.scene.studio && let Some(handle)=handle
        && let Some(pieces)=e.session.splices.as_deref() {
        // CC-95. Overlaps can span many shorter overlays. Skip only the
        // prefix whose maximum end is already behind the playhead.
        let intervals = &session.overlay_intervals;
        let stop = intervals.partition_point(|&(start, _, _)| start <= cursor);
        let first = intervals[..stop].partition_point(|&(_, end, _)| end <= cursor);
        let mut objects = intervals[first..stop].iter()
            .filter_map(|&(_, _, i)| pieces.get(i))
            .filter(|p| cursor < p.start + p.len && !session.poses.get(&p.id).is_some_and(|v|v.locked))
            .collect::<Vec<_>>();
        objects.sort_unstable_by_key(|p|(view.piece==Some(p.id),
            session.poses.get(&p.id).map_or(p.track.unwrap_or_default() as i32,|v|v.z),
            session.occurrence_index.get(&p.id).copied()));
        for p in objects {
            // Placement tools own the visible handles only on a selected,
            // unlocked object. Ordinary selection still allows inspection.
            editing |= view.piece == Some(p.id) && matches!(e.panel,
                P::Action("Position", "CC-96") | P::Action(_, "CC-97" | "CC-95"));
            let (x,y,z)=e.session.scene_placements.get(&p.id).map_or((0.,0.,1.),|(_,x,y,z,_)|(*x as f32/100.,*y as f32/100.,*z as f32/100.));
            let aspect=session.source_index.get(&p.source).and_then(|&i|session.items.get(i)).filter(|a|a.height>0).map_or(1.,|a|a.width as f32/a.height as f32*if session.layouts_v1.size[1]>0{session.layouts_v1.size[1] as f32/session.layouts_v1.size[0] as f32}else{9./16.});
            let (w,h)=(z*aspect.min(1.),z*aspect.recip().min(1.));
            let mut r=e.session.poses.get(&p.id).map(|pose|pose.rect).unwrap_or([0.5+x-w/2.,0.5+y-h/2.,w,h]);
            if let Some((_,drag))=view.canvas_move.filter(|m|m.0==p.id){r=drag;}
            else if let Some(pose)=e.session.poses.get(&p.id) && let Some((id,_))=pose.recording
                && let Some(parent)=session.occurrence_index.get(&id).and_then(|&i|pieces.get(i)).filter(|q|q.start<=cursor && cursor<q.start+q.len) {
                let session=&e.session;
                let at=cursor;
                let mut current=[0.,0.,1.];
                        if let Some(&(lo,hi,[l,t,r,b],zoom,smooth))=session.focus.get(&parent.id) {
                            let tick=parent.offset+((at-parent.start) as i128*parent.source_len.unwrap_or(parent.len) as i128/parent.len as i128) as i64;
                            let d=(((hi-lo)/20).clamp(1,16800)) as f32;
                            let mut phase=((tick-lo).min(hi-tick) as f32/d).clamp(0.,1.);
                            if smooth {phase=phase*phase*(3.-2.*phase);}
                            let ratio=session.source_index.get(&parent.source).and_then(|&i|session.items.get(i)).filter(|a|a.height>0).map_or(1.,|a|a.width as f32/a.height as f32*if session.layouts_v1.size[1]>0{session.layouts_v1.size[1] as f32/session.layouts_v1.size[0] as f32}else{9./16.});
                            let (sx,sy)=(ratio.min(1.),ratio.recip().min(1.));
                            let size=(100./zoom as f32).max((sx*(r-l) as f32).max(sy*(b-t) as f32)/8000.).min(1.);
                            let origin=|v:u16,s:f32| ((1.-s)*0.5+s*v as f32/20000.-size/2.).clamp(0.,1.-size)*phase;
                            current=[origin(l+r,sx),origin(t+b,sy),1.-phase*(1.-size)];
                        }
                        if let Ok(display)=creator_graphics::cc_096::reanchor_overlay(&Default::default(),pose,None,pose.z,current){r=display.rect;}
            }
            let mut ghost=None;
            if view.piece==Some(p.id) && let P::Action(mode,"CC-97")=e.panel {
                let m=e.session.poses.get(&p.id).and_then(|v|v.motion).unwrap_or([0,3,0,400,400,-25,0,100,100,1]);
                let mut d=[m[5] as f32*m[7] as f32/10000.,m[6] as f32*m[7] as f32/10000.];
                if mode=="Endpoint" {
                    for i in 0..2 {if view.canvas_move.is_none(){r[i]+=d[i];}d[i]= -d[i];}
                }
                ghost=Some(d);
            }
            stage=stage.push(canvas(SceneStage{shape,image:handle.clone(),scale:100,position:[0;2],ghost,
                canvas:Some((p.id,e.media_revision,r,view.zoom.max(1.),view.pan,view.piece==Some(p.id)))}).width(Fill).height(Fill));
        }
    }
    if matches!(e.panel,P::Action(_,"CC-102")) || matches!(e.panel,P::Action("Position","CC-96")) && view.piece.and_then(|id|e.session.poses.get(&id)).is_some_and(|p|p.snap) {
        stage=stage.push(w::responsive(move|size| {
            let s=iced::ContentFit::Contain.fit(shape,size);
            let safe=if shape.width<shape.height{0.8}else{0.9};
            container(container(Space::new(Fill,Fill)).width(s.width*safe).height(s.height*safe)
                .style(|_|face(Color::TRANSPARENT,CYAN.scale_alpha(0.6),0.,1.))).center_x(Fill).center_y(Fill).into()
        }));
    }
    let status = view.status.or_else(|| {
        selected.map(|a| {
            if let Some(reason) = a.unavailable {
                reason
            } else if !a.inspected {
                "Missing source · Import to reconnect"
            } else if picking {
                if view.zoom >= 8. { "Click a detail to center it" } else { "Click a detail to zoom in" }
            } else if !view.sequence && creator_probe::is_still(&a.format) {
                "Image"
            } else if view.playing {
                "Playing"
            } else {
                "Paused"
            }
        })
    });
    if let Some(reason) = status.filter(|_| !view.closed && (!editing || view.status.is_some())) {
        // Keep range feedback in the overlay so setting an endpoint never
        // moves the scrubber beneath the pointer, even in a narrow drawer.
        let detail = if reason == "Scrubbing…"
            && let Some(config) = &e.perf.config
        {
            let accelerator = if config.settings.mode == creator_resources::Mode::Cpu {
                None
            } else if config.route.selected.contains("MLX") {
                Some("Apple MLX Accelerator")
            } else {
                config.route.device.as_deref()
            };
            let device = accelerator
                .map(|name| format!(" · {name}"))
                .unwrap_or_default();
            format!(
                "{reason}  Loading CPU · {} cores · {}{device}",
                e.diagnostics.cores,
                e.diagnostics
                    .hpc
                    .split(" · ")
                    .take(2)
                    .collect::<Vec<_>>()
                    .join(" · ")
            )
        } else if matches!(reason, "Paused" | "Preparing seek…")
            && (e.perf.proxy.as_ref().is_some_and(|(_, p)| p.indexing.load(std::sync::atomic::Ordering::Acquire))
                || e.perf.chunks.values().any(|s| !s.complete.load(std::sync::atomic::Ordering::Acquire)
                    && !s.cancelled.load(std::sync::atomic::Ordering::Acquire)))
            && !bounded
        {
            format!("{reason}  ·  Indexing for fast seeking…")
        } else if !bounded {
            reason.to_owned()
        } else if inner_width >= 575. {
            format!("{reason}   ·   {} – {}", stamp(start), stamp(end))
        } else {
            format!("{reason}\n{}–{}", stamp(start), stamp(end))
        };
        let available = if video.is_some() {
            (inner_width - 180.).max(70.)
        } else {
            inner_width - 16.
        };
        let chip = container(text(detail).size(if available < 160. { 11.5 } else { 12. }))
            .padding([6, 8])
            .max_width(available)
            .style(quiet);
        stage = stage.push(container(chip).padding(6));
    }
    let show_tools = view.hovering && !editing && video.is_some() && handle.is_some();
    if show_tools {
        // CC-52.03. These controls affect this viewer only. Fit resets pan.
        let scale = view.zoom.max(1.);
        let magnifier = row![
            tool("Pan", M::Mode(!e.pan), e.pan, 28.),
            pill("−", M::Zoom((scale / 1.25).max(1.)), 0)
                .width(27)
                .height(28),
            tooltip(
                button(
                    container(text(format!("{:.0}%", scale * 100.)).size(12))
                        .center_x(52)
                        .center_y(28)
                )
                .padding(0)
                .style(|t, s| style(t, 1, s))
                .on_press(M::Zoom(1.)),
                text("Fit viewer").size(12),
                tooltip::Position::Bottom
            )
            .style(quiet),
            pill("+", M::Zoom((scale * 1.25).min(8.)), 0)
                .width(27)
                .height(28),
        ]
        .align_y(Center)
        .spacing(1);
        stage = stage.push(
            container(container(magnifier).padding(3).style(quiet))
                .align_right(Fill)
                .padding(6),
        );
    }
    // CC-54 / CC-84. Import and waveform generation are distinct passes.
    // Use bytes already hashed and samples already decoded. Never seek for an ETA.
    let checking = e.import_progress.as_ref()
        .and_then(|meter| meter.try_lock().ok().map(|info| info.clone()))
        .and_then(|info| {
            let elapsed = info.started?.elapsed().as_secs_f64();
            let fraction = info.bytes as f64 / info.size.max(1) as f64;
            Some(("Checking", info.name, info.ordinal, info.count, fraction,
                (fraction > 0. && fraction < 1. && elapsed >= 0.5)
                    .then(|| elapsed * (1. - fraction) / fraction), "for file"))
        });
    let preparing = checking.or_else(|| {
        let job = e.perf.preparation.as_ref()?;
        let counters = e.perf.active.as_ref()?;
        use std::sync::atomic::Ordering::Relaxed;
        if counters.waiting_for_space.load(Relaxed) {
            return Some(("Queued", "Free disk space to resume".into(), job.ordinal,
                job.count, job.finished_ms as f64 / job.total_ms.max(1) as f64, None, "disk"));
        }
        let duration = job.current_ms.max(1) as f64;
        let video_ms = counters.video.load(Relaxed) as f64 * 1000. / creator_analysis::VIDEO_FPS as f64;
        let audio_ms = counters.audio.load(Relaxed) as f64 * 1000. / creator_analysis::AUDIO_RATE as f64;
        let decoded = match (job.video, job.audio) {
            (true, true) => (video_ms.min(duration) + audio_ms.min(duration)) / 2.,
            (true, false) => video_ms.min(duration),
            _ => audio_ms.min(duration),
        };
        let total = job.total_ms.max(1) as f64;
        let done = job.finished_ms as f64 + decoded;
        // A fast audio stream may finish before the first video sample.
        // Use the active picture rate on videos and PCM rate on sound-only files.
        let eta = job.first_sample.and_then(|(when, first)| {
            let (ms, rate) = if job.video {
                (video_ms, creator_analysis::VIDEO_FPS)
            } else {
                (audio_ms, creator_analysis::AUDIO_RATE)
            };
            let processed = ms - first as f64 * 1000. / rate as f64;
            let elapsed = when.elapsed().as_secs_f64();
            let remaining = total - job.finished_ms as f64 - ms;
            (elapsed >= 0.5 && processed >= 1000. && ms < duration)
                .then(|| elapsed * remaining / processed)
        });
        Some(("Timeline", job.name.clone(), job.ordinal, job.count, done / total, eta, "left"))
    });
    if let Some((phase, name, item, count, fraction, eta, scope)) = preparing {
        let fraction = fraction.clamp(0., 0.99) as f32;
        let label = format!("{phase} {item}/{count}  ·  {}",
            short(&name, ((inner_width - 160.) / 8.).clamp(6., 36.) as usize));
        let timing = match eta {
            Some(seconds) => {
                let secs = seconds.ceil().max(1.) as u64;
                format!("~{}:{:02} {scope}", secs / 60, secs % 60)
            }
            None if scope == "disk" => "Low disk".to_owned(),
            None if fraction >= 0.99 => "Finishing…".to_string(),
            None => "Estimating…".to_string(),
        };
        let meter = column![
            text(label).size(12),
            w::progress_bar(0.0..=1.0, fraction).height(4),
            text(format!("{:.0}%  ·  {timing}", fraction * 100.)).size(11),
        ].spacing(4);
        stage = stage.push(
            container(container(meter).padding([7, 10]).width((inner_width - 16.).clamp(1., 380.)).style(quiet))
                .align_bottom(Fill).center_x(Fill).padding(8),
        );
    }
    let volume = e.volume.load(std::sync::atomic::Ordering::Acquire);
    if duration > 0 && view.volume_open {
        let slider = w::vertical_slider(0u8..=100, volume, M::Volume)
            .width(24)
            .height((height - 145.).clamp(45., 112.))
            .style(|theme, state| {
                let mut track = w::slider::default(theme, state).with_circular_handle(6);
                let aqua = tone(theme, CYAN);
                track.rail.width = 5.;
                track.rail.backgrounds = (
                    Background::Gradient(
                        gradient::Linear::new(Degrees(180.))
                            .add_stop(0., aqua)
                            .add_stop(1., tone(theme, iced::color!(0x1263ff)))
                            .into(),
                    ),
                    tone(theme, iced::color!(0x304a62)).into(),
                );
                track.handle.background = aqua.into();
                track
            });
        let dial = column![slider, text(format!("{volume}%")).size(11)]
            .align_x(Center)
            .spacing(5);
        stage = stage.push(
            container(opaque(container(dial).padding([10, 5]).center_x(42).style(|t| {
                face(tone(t, iced::color!(0x0c2135)), tone(t, LINE), 20., 1.)
            })))
            .align_right(Fill)
            .align_bottom(Fill)
            .padding(iced::Padding::new(0.).right(if inner_width >= 575. { 41. } else { 33. })),
        );
    }
    // CC-40.02 / CC-52.01–02. Keep the 48 kHz integer clock in the
    // dispatcher. The scrubber is relative to the selection, including the
    // exclusive stop. A narrow viewer wraps controls without losing any.
    // In an empty project show the real transport with input disabled
    // for the duration of the tour. Never synthesize a seek or media.
    let touring = e.spotlight.as_ref().is_some_and(|s| matches!(s.target,
        "previous" | "next" | "play" | "stop" | "in" | "out"));
    let bar: El = if duration > 0 || touring {
        static GLYPHS: std::sync::LazyLock<[svg::Handle; 7]> = std::sync::LazyLock::new(|| {
            let paths = [
                "M5 5V19 M19 5L10 12L19 19Z",
                "M8 5V19M16 5V19",
                "M19 5V19 M5 5L14 12L5 19Z",
                "M3 9H7L12 5V19L7 15H3Z M16 9L22 15M22 9L16 15",
                "M6 4L20 12L6 20Z", "M5 5H19V19H5Z", "M5 5L19 19M5 19L19 5",
            ];
            paths.map(|d| {
                let icon = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{d}" fill="none" stroke="white" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"/></svg>"#
                );
                svg::Handle::from_memory(icon.into_bytes())
            })
        });
        let transport = |index: usize, name: &'static str, msg: M, on: bool| -> El<'static> {
            let push = matches!(index, 1 | 4..=6);
            let pressure = e
                .pulse
                .filter(|(i, _, _)| *i == if index == 4 { 1 } else { index })
                .map_or(0., |(_, _, value)| value);
            let size = if push {
                26.
            } else if index == 3 {
                30.
            } else {
                21.
            };
            let icon = svg(GLYPHS[index].clone())
                .width(15. - pressure * 2.)
                .height(15. - pressure * 2.)
                .style(|t, _| svg::Style {
                    color: Some(tone(t, INK)),
                });
            let id = match index {
                0 => "previous", 1 | 4 => "play", 2 => "next", 5 => "stop", _ => "",
            };
            locate!(e, id, tooltip(
                button(container(icon).center_x(size).center_y(size))
                    .padding(0)
                    .style(move |t, s| {
                        let mut face = style(t, if on { 2 } else { 0 }, s);
                        if push && !mono(t) {
                            let depth = if matches!(s, button::Status::Pressed) {
                                1.
                            } else {
                                pressure
                            };
                            let highlight = if matches!(s, button::Status::Hovered) {
                                CYAN
                            } else if on {
                                iced::color!(0x169bed)
                            } else {
                                iced::color!(0x32618a)
                            };
                            let base = if on {
                                iced::color!(0x2758e7)
                            } else {
                                iced::color!(0x112841)
                            };
                            face.background = Some(Background::Gradient(
                                gradient::Linear::new(Degrees(155.))
                                    .add_stop(0., highlight)
                                    .add_stop((0.95 - depth * 0.72).clamp(0.1, 1.), base)
                                    .into(),
                            ));
                            face.border = Border::default()
                                .rounded(20)
                                .width(1.)
                                .color(highlight.scale_alpha(0.6));
                            face.shadow = iced::Shadow {
                                color: Color::BLACK.scale_alpha(0.46),
                                offset: iced::Vector::new(0., 2. - 3. * depth),
                                blur_radius: 4. - depth * 3.,
                            };
                        }
                        face
                    })
                    .on_press_maybe((duration > 0).then_some(msg)),
                text(match name {
                    "Play" => "Play  ·  Space",
                    "Pause" => "Pause  ·  Space",
                    _ => name,
                }).size(12),
                tooltip::Position::Top,
            )
            .gap(3)
            .padding(7)
            .style(quiet))
        };
        let play = if view.playing {
            transport(1, "Pause", M::PlayPause, true)
        } else {
            transport(4, "Play", M::PlayPause, true)
        };
        let sound = if volume == 0 {
            transport(3, "Volume", M::VolumePanel, view.volume_open)
        } else {
            tool("Volume", M::VolumePanel, view.volume_open, 30.)
        };
        let steps = row![
            transport(0, "Previous frame", M::Step(-1), false),
            play,
            transport(5, "Stop", M::StopViewer, false),
            transport(2, "Next frame", M::Step(1), false),
            transport(6, "Close viewer", M::CloseViewer, false),
        ]
        .spacing(2)
        .align_y(Center);
        let range = row![
            locate!(e, "in", pill("In", M::SetIn, if start > 0 { 2 } else { 1 })
                .width(32)
                .height(27).on_press_maybe((duration > 0).then_some(M::SetIn))),
            locate!(e, "out", pill("Out", M::SetOut, if end < duration { 2 } else { 1 })
                .width(41)
                .height(27).on_press_maybe((duration > 0).then_some(M::SetOut))),
            locate!(e, "all", pill("All", M::ClearRange, if bounded { 1 } else { 0 })
                .width(34)
                .height(27).on_press_maybe((duration > 0).then_some(M::ClearRange))),
        ]
        .spacing(3)
        .align_y(Center);
        let screen = tool("Full screen", M::ViewerFullscreen, view.fullscreen, 30.);
        // CC-52.01. Keep the scrubber's hit area steady when digits of
        // different widths replace one another during a drag.
        let total = stamp(duration);
        let label = text(format!("{}  /  {total}", stamp(cursor)))
            .font(iced::Font::MONOSPACE).size(11)
            .width(154. + 16. * total.len().saturating_sub(9) as f32)
            .wrapping(w::text::Wrapping::None);
        let seek = w::slider(
            0.0..=(end - start) as f64,
            (cursor - start) as f64,
            move |t| {
                // Match the ruler's 60 Hz project grid so nearby seeks reuse the decoder.
                let requested = start.saturating_add(t.round() as i64).min(end.saturating_sub(1));
                M::PointerScrub((requested / 800 * 800).max(start))
            },
        )
        .on_release(M::ReleaseScrub)
        .height(24)
        .style(|theme, state| {
            let mut track = w::slider::default(theme, state).with_circular_handle(6);
            let ink = tone(theme, CYAN);
            track.rail.backgrounds = (
                ink.into(),
                if mono(theme) {
                    EDGE
                } else {
                    iced::color!(0x37536a)
                }
                .into(),
            );
            track.handle.background = ink.into();
            track
        });
        if duration == 0 {
            row![steps, horizontal_space(), hint("Load a clip to use playback controls"), horizontal_space(), range]
                .spacing(4).align_y(Center).into()
        } else if inner_width >= 575. {
            row![steps, label, seek, range, sound, screen]
                .align_y(Center)
                .spacing(8)
                .into()
        } else {
            let small = column![
                row![
                    steps,
                    horizontal_space(),
                    range,
                    horizontal_space(),
                    sound,
                    screen
                ]
                .align_y(Center)
            ]
            .spacing(3);
            small
                .push(row![label, seek].align_y(Center).spacing(8))
                .into()
        }
    } else if !view.sequence && active.is_some_and(|a| creator_probe::is_still(&a.format)) {
        row![hint("Still image"), horizontal_space(),
            tool("Full screen", M::ViewerFullscreen, view.fullscreen, 30.)]
            .height(30).align_y(Center).into()
    } else {
        row![
            glyph("Play").width(18).height(18).opacity(0.45_f32),
            hint("00:00  /  00:00"),
            container(Space::new(Fill, 3.)).style(|t| face(
                if mono(t) {
                    EDGE
                } else {
                    iced::color!(0x37536a)
                },
                LINE,
                2.,
                0.
            )),
            glyph("Volume").width(17).height(17).opacity(0.45_f32),
            glyph("Full screen").width(17).height(17).opacity(0.45_f32)
        ]
        .height(30)
        .align_y(Center)
        .spacing(12)
        .into()
    };
    let adjustable = duration > 0 && !e.scene.studio;
    let bar = container(bar)
        .padding([6, 9])
        .width(Fill)
        .style(|t| surface(t, iced::color!(0x0d2132), LINE, 15., 0., true));
    let inner = monitor(e, stage, bar.into(), inner_width, cursor, duration, adjustable && show_tools, false);
    let backdrop = video.and(e.preview_backdrop);
    container(inner)
        .width(width)
        .height(Fill)
        .padding(inset)
        .style(move |t| {
            if let Some(gray) = backdrop {
                return face(Color::from_rgb8(gray, gray, gray), EDGE, 26., 5.);
            }
            surface(
                t,
                blend(iced::color!(0x102e46), DEEP),
                iced::color!(0x1d405a),
                26.,
                5.,
                false,
            )
        })
        .into()
}

// CC-52 / CC-87 / CC-156. Both surfaces share one hover scope and
// transport. A studio speed change must never commit a video layer edit.
fn monitor<'a>(e: &Editor, mut stage: w::Stack<'a, M>, bar: El<'a>, inner_width: f32,
    cursor: i64, duration: i64, show_tools: bool, studio: bool) -> El<'a> {
    let view = &e.viewer;
    let alpha = view.controls_alpha;
    if show_tools && alpha > 0. && (studio || !view.volume_open) {
        use super::MonitorMenu::{Backdrop, Quality, Speed};
        let cuts = if studio { &[][..] } else { e.session.splices.as_deref().map(Vec::as_slice).unwrap_or(&[]) };
        let track = match view.options {
            Some(Speed(track, _)) => track,
            _ if !studio && view.range.is_some_and(|(_,_,mask)| mask & 1 != 0 && mask != 7) => view.range_track,
            _ => e.selected_layer.as_ref().and_then(|(id, _)| {
                e.session.rows.iter().find(|r| r.0 == *id && r.2 == "Video")
                    .map(|r| r.0.saturating_sub(2) as u32)
            }).or_else(|| {
                view.piece.and_then(|id| cuts.iter().find(|p| p.id == id && p.lanes & 1 != 0))
                    .map(|p| p.track.unwrap_or_default())
            }).or_else(|| {
                cuts.iter().filter(|p| p.lanes & 1 != 0 && cursor >= p.start && cursor < p.start + p.len)
                    .map(|p| p.track.unwrap_or_default()).max()
            }).unwrap_or(0),
        };
        let row_id = if track == 0 { 1 } else { 2 + u64::from(track) };
        let row_name = e.session.rows.iter().find(|r| r.0 == row_id)
            .map(|r| short(&r.1, 20)).unwrap_or_else(|| "Video".into());
        let mut current = None;
        let mut mixed = false;
        let mut source_ticks = 0i64;
        let mut selected_ticks = 0i64;
        let mut attached = 0usize;
        let selected = (!studio).then(|| view.range.filter(|r| r.2 & 1 != 0 && (r.2==7 || view.range_track==track))
            .map(|r| (r.0,r.1)).or_else(||view.piece.and_then(|id|cuts.iter()
                .find(|p|p.id==id && p.lanes&1!=0 && p.track.unwrap_or_default()==track).map(|p|(p.start,p.start+p.len))))
            .or_else(||(view.start>0 || view.end>0).then_some((view.start, if view.end>0 {view.end}else{duration}))))
            .flatten();
        for p in cuts.iter().filter(|p| p.lanes & 1 != 0 && p.track.unwrap_or_default() == track) {
            let span = p.source_len.unwrap_or(p.len);
            let (a,b) = selected.unwrap_or((0,duration));
            let lo = p.start.max(a);
            let hi = (p.start+p.len).min(b);
            if hi<=lo {continue;}
            let edge = |at:i64| (i128::from(at-p.start)*i128::from(span)/i128::from(p.len)) as i64;
            let source = (edge(hi)-edge(lo)).max(1);
            selected_ticks = selected_ticks.saturating_add(hi-lo);
            attached += usize::from(p.lanes&2!=0 || p.paired_audio.is_some());
            let rate = (span as f64 * 1000. / p.len as f64).round() as u32;
            mixed |= current.is_some_and(|old| old != rate);
            current = Some(rate);
            source_ticks = source_ticks.saturating_add(source);
        }
        if studio || !view.sequence {
            mixed = false;
            source_ticks = selected.map_or(duration, |(lo,hi)| hi-lo);
            selected_ticks = source_ticks;
            current = Some(if studio { view.studio_rate.unwrap_or(1000) } else { 1000 });
        }
        let factor = |rate: u32| format!("{}×", rate as f64 / 1000.);
        let speed = if mixed { "Mixed".into() } else { current.map_or("—".into(), factor) };
        let quality = e.preview_height.map_or("Fast".to_string(), |h| {
            if h == 2160 { "4K UHD".to_string() } else { format!("{h}p") }
        });
        let chip = move |label: String, active: bool, msg: Option<M>| {
            button(container(text(label).size(13)).center_x(Fill))
                .padding([6, 5])
                .width(Fill)
                .style(move |_, status| {
                    let fill = if active { iced::color!(0x216c9c) }
                        else if status == button::Status::Hovered { iced::color!(0x42536a) }
                        else { iced::color!(0x243346) };
                    button::Style {
                        background: Some(fill.scale_alpha(alpha).into()),
                        text_color: Color::WHITE.scale_alpha(alpha * if status == button::Status::Disabled { 0.48 } else { 1. }),
                        border: Border::default().rounded(8),
                        ..Default::default()
                    }
                })
                .on_press_maybe(if view.hovering { msg } else { None })
        };
        let buttons = row![
            chip(format!("Speed  {speed}"), matches!(view.options, Some(Speed(..))),
                current.filter(|_| studio || !e.busy && !e.export.busy)
                    .map(|_| M::MonitorOptions(Speed(track, e.media_revision)))),
            chip(format!("Resolution  {quality}"), view.options == Some(Quality),
                Some(M::MonitorOptions(Quality))),
            chip("Background".into(), view.options == Some(Backdrop),
                Some(M::MonitorOptions(Backdrop))),
        ].spacing(5);
        let mut controls = column![].spacing(7);
        if let Some(options) = view.options {
            let mut choices = column![].spacing(5);
            match options {
                Backdrop => {
                    choices = choices.push(text("Viewer background").size(14).color(Color::WHITE));
                    for group in [0x80u8, 0x68, 0x54, 0x44, 0x33, 0x23, 0x12, 0].chunks(4) {
                        let mut line = row![].spacing(5);
                        for &gray in group {
                            let selected = e.preview_backdrop == Some(gray);
                            let swatch = Color::from_rgb8(gray, gray, gray);
                            let label = format!("#{gray:02X}{gray:02X}{gray:02X}");
                            let tile = column![
                                container(Space::new(Fill, 30.))
                                    .style(move |_| face(swatch, Color::WHITE.scale_alpha(0.25), 5., 1.)),
                                text(label).size(11)
                            ].align_x(Center).spacing(4);
                            line = line.push(button(tile).width(Fill).padding(4)
                                .style(move |_, status| button::Style {
                                    text_color: if selected { CYAN } else { Color::WHITE },
                                    border: Border::default().rounded(8).width(2)
                                        .color(if selected { CYAN } else if status == button::Status::Hovered {
                                            Color::WHITE
                                        } else { Color::TRANSPARENT }),
                                    ..Default::default()
                                })
                                .on_press(M::PreviewBackdrop(Some(gray))));
                        }
                        choices = choices.push(line);
                    }
                    choices = choices.push(chip("Use app theme".into(), e.preview_backdrop.is_none(),
                        Some(M::PreviewBackdrop(None))));
                    choices = choices.push(text("Viewer only · Export stays unchanged").size(11).color(Color::WHITE));
                }
                Quality => {
                    choices = choices.push(text("Preview resolution").size(14).color(Color::WHITE));
                    for group in [0u32, 2160, 1440, 1080, 720, 540, 480, 360, 240, 144].chunks(2) {
                        let mut line = row![].spacing(5);
                        for &side in group {
                            let value = (side != 0).then_some(side);
                            let label = match side {
                                0 => "Auto · Fast".into(),
                                2160 => "4K UHD".into(),
                                1080 => "1080p HD".into(),
                                _ => format!("{side}p"),
                            };
                            line = line.push(chip(label, e.preview_height == value, Some(M::PreviewQuality(value))));
                        }
                        choices = choices.push(line);
                    }
                    choices = choices.push(text("Export resolution stays unchanged.").size(11).color(Color::WHITE));
                }
                Speed(track, revision) => {
                    let apply_rate = |rate| if studio { M::StudioRate(rate) }
                        else { M::ApplySpeed(track, rate, revision, selected.map(|(a,b)|(a,b,false))) };
                    let heading = if studio { "Preview speed".to_string() }
                        else { format!("Playback speed · {row_name}") };
                    choices = choices.push(text(heading).size(14).color(Color::WHITE));
                    let gap_ticks = selected.map_or(0, |(a,b)| (b-a).saturating_sub(selected_ticks).max(0));
                    let projected = |rate:u32| ((source_ticks as f64 * 1000. / rate as f64).round() as i64).saturating_add(gap_ticks);
                    for group in [250, 500, 750, 1000, 1250, 1500, 2000, 3000, 4000].chunks(3) {
                        let mut line = row![].spacing(5);
                        for &rate in group {
                            let label = if studio {factor(rate)} else {
                                format!("{} · {:.2}s",factor(rate),projected(rate) as f64 / 48000.)
                            };
                            line = line.push(chip(label, !mixed && current == Some(rate),
                                Some(apply_rate(rate))));
                        }
                        choices = choices.push(line);
                    }
                    let custom = view.speed_input.trim().parse::<f64>().ok()
                        .filter(|s| (0.25..=4.).contains(s) && (s * 1000. - (s * 1000.).round()).abs() < 1e-8)
                        .map(|s| (s * 1000.).round() as u32);
                    let apply = custom.map(apply_rate);
                    choices = choices.push(row![
                        text_input("Custom 0.25–4", &view.speed_input).size(13).width(132)
                            .on_input(M::SpeedInput).on_submit_maybe(apply.clone()),
                        chip("Apply".into(), false, apply)
                    ].align_y(Center).spacing(5));
                    let detail = if !view.speed_input.is_empty() && custom.is_none() {
                        if view.speed_input.trim().parse::<f64>() == Ok(0.) {
                            "Zero is a freeze frame. Use a hold instead of a speed change.".into()
                        } else { "Unsupported speed. Use 0.25–4 with up to 3 decimals.".into() }
                    } else if studio {
                        "Preview only · Sound muted at speeds other than 1×".into()
                    } else if let Some(rate) = custom.or(current.filter(|_| !mixed)) {
                        let ticks = projected(rate);
                        let scope = if selected.is_some() {"Selection"} else {"Video row"};
                        format!("{scope} · {} · ~{ticks} samples at 48 kHz", clock((ticks / 48) as u64))
                    } else {
                        "Applies to this layer and export".into()
                    };
                    choices = choices.push(text(detail).size(11).color(Color::WHITE));
                    if !studio {
                        let (a,b)=selected.unwrap_or((0,duration));
                        let links=e.session.connections.keys().filter(|id| e.session.occurrence_index.get(id)
                            .and_then(|&i| cuts.get(i)).is_some_and(|p|p.start>=a && p.start<b)).count();
                        let markers=e.session.chapters.iter().filter(|c| c.source.is_some() && c.at.is_some_and(|t|t>=a && t<b)).count();
                        choices=choices.push(text(format!("Pitch preserved · {attached} audio pairs · {links} links · {markers} markers")).size(11).color(Color::WHITE));
                        if e.wait_context.is_some() {
                            choices=choices.push(chip("Scanning for waits · Cancel".into(),true,Some(M::CancelWaitScan)));
                        } else if let Some((_,_,waits))=view.waits.as_ref().filter(|(t,r,_)|*t==track && *r==revision)
                            && let Some(&(lo,hi))=waits.last() {
                            choices=choices.push(text(format!("Quiet, still interval   {} – {}",clock((lo/48) as u64),clock((hi/48) as u64))).size(12).color(CYAN))
                                .push(row![
                                    chip("Keep".into(),false,Some(M::SkipWait)),
                                    chip("Cut to 0.5 s".into(),false,Some(M::ApplySpeed(track,1000,revision,Some((lo,hi,true))))),
                                    chip("Speed to 4×".into(),false,Some(M::ApplySpeed(track,4000,revision,Some((lo,hi,false)))))
                                ].spacing(4));
                        } else {
                            choices=choices.push(chip("Speed up waiting".into(),false,Some(M::FindWaits(track,revision,selected))));
                        }
                    }
                }
            }
            controls = controls.push(scrollable(choices).height(iced::Length::Shrink)
                .width(Fill));
        }
        let panel = container(controls.push(buttons)).padding(7)
            .width((inner_width - 18.).clamp(1., 408.))
            .style(move |_| face(iced::color!(0x0d1827).scale_alpha(alpha * 0.94),
                Color::WHITE.scale_alpha(alpha * 0.15), 14., 1.));
        stage = stage.push(container(opaque(panel)).align_right(Fill).align_bottom(Fill).padding(8));
    }
    // Track the stage even when tools are hidden. Esc can then reveal
    // them under a stationary cursor. The transport is outside this area.
    let area = w::mouse_area(stage).on_enter(M::MonitorHover(true)).on_exit(M::MonitorHover(false));
    let area = if view.hovering { area } else { area.on_move(|_| M::MonitorHover(true)) };
    column![area, bar].spacing(if studio { 12 } else { 6 }).height(Fill).into()
}

// CC-92/93. Hit-test and draw in the same fitted picture, excluding the letterbox.
struct CameraGuide{
    camera:creator_contracts::domain::CameraMove,
    rect:Rectangle,
    outline:Option<Rectangle>,
    scan:Option<std::sync::Arc<creator_graphics::cc_093::PanPlan>>,
}
#[derive(Clone,Copy)]
enum CameraDrag {
    Point(usize),
    Size(mouse::Interaction, Point, Rectangle),
}
impl canvas::Program<M> for CameraGuide{
    type State=Option<CameraDrag>;
    fn mouse_interaction(&self,drag:&Self::State,b:Rectangle,c:mouse::Cursor)->mouse::Interaction{
        use mouse::Interaction::*;
        if let Some(CameraDrag::Size(cursor,..))=drag {return *cursor}
        if drag.is_some(){return Crosshair}
        let Some(p)=c.position_in(b).filter(|p|self.rect.contains(*p)) else{return mouse::Interaction::default()};
        if let Some(bounds)=self.outline {
            let v=p-bounds.center();
            let (x,y)=(v.x.abs(),v.y.abs());
            let (rx,ry)=(bounds.width*0.5,bounds.height*0.5);
            let diagonal=if v.x*v.y>=0.{ResizingDiagonallyDown}else{ResizingDiagonallyUp};
            if self.camera.shape==creator_contracts::domain::CameraShape::Circle {
                if (x.hypot(y)-rx).abs()<=7f32.min(rx*0.65) {
                    return if y<x*0.45{ResizingHorizontally}else if x<y*0.45{ResizingVertically}else{diagonal}
                }
            }else{
                let horizontal=(x-rx).abs()<=7f32.min(rx*0.65);
                let vertical=(y-ry).abs()<=7f32.min(ry*0.65);
                if horizontal && vertical {return diagonal}
                if horizontal && y<=ry {return ResizingHorizontally}
                if vertical && x<=rx {return ResizingVertically}
            }
        }
        Crosshair
    }
    fn update(&self,drag:&mut Self::State,event:canvas::Event,b:Rectangle,c:mouse::Cursor)
        ->(canvas::event::Status,Option<M>){
        use canvas::event::Status::{Captured,Ignored};
        use mouse::Event::*;
        let r=self.rect;
        let point=|p:Point|[((p.x-r.x)/r.width),((p.y-r.y)/r.height)].map(|x|(10000.*x.clamp(0.,1.)).round() as u16);
        match event {
            canvas::Event::Mouse(ButtonPressed(mouse::Button::Left))=>{
                let Some(p)=c.position_in(b).filter(|p|r.contains(*p)) else{return (Ignored,None)};
                let cursor=self.mouse_interaction(drag,b,c);
                if cursor!=mouse::Interaction::Crosshair && let Some(bounds)=self.outline {
                    *drag=Some(CameraDrag::Size(cursor,p,bounds));
                    return (Captured,None)
                }
                let m=&self.camera;
                let i=if m.mode==creator_contracts::domain::CameraMode::Focus {0}else{
                    m.points.iter().position(|q|p.distance(Point::new(r.x+r.width*q[0] as f32/10000.,r.y+r.height*q[1] as f32/10000.))<10.)
                        .unwrap_or(m.points.len())
                };
                *drag=Some(CameraDrag::Point(i));
                (Captured,Some(M::CameraPoint(i,point(p))))
            }
            canvas::Event::Mouse(CursorMoved{position}) if drag.is_some()=>{
                use creator_contracts::domain::CameraShape;
                use mouse::Interaction::{ResizingHorizontally,ResizingVertically};
                let p=Point::new(position.x-b.x,position.y-b.y);
                match drag.unwrap() {
                    CameraDrag::Point(i) if i<self.camera.points.len()=>(Captured,Some(M::CameraPoint(i,point(p)))),
                    CameraDrag::Point(_)=>(Captured,None),
                    CameraDrag::Size(cursor,start,bounds)=>{
                        // Measure both sides from the original center. Retain
                        // the grab offset, even after crossing the opposite edge.
                        let initial=start-bounds.center();
                        let now=p-bounds.center();
                        let dx=now.x.abs()-initial.x.abs();
                        let dy=now.y.abs()-initial.y.abs();
                        let dim=|pixels:f32,extent:f32|(10000.*pixels/extent).round().clamp(100.,10000.) as u16;
                        let size=if self.camera.shape==CameraShape::Rectangle {
                            [dim(bounds.width+if cursor==ResizingVertically{0.}else{2.*dx},r.width),
                             dim(bounds.height+if cursor==ResizingHorizontally{0.}else{2.*dy},r.height)]
                        }else{
                            let delta=if self.camera.shape==CameraShape::Circle {
                                now.x.hypot(now.y)-initial.x.hypot(initial.y)
                            }else if cursor==ResizingHorizontally{dx}else if cursor==ResizingVertically{dy}
                            else{(dx+dy)*0.5};
                            [dim(bounds.width+2.*delta,r.width.min(r.height));2]
                        };
                        (Captured,Some(M::CameraResize(size)))
                    }
                }
            }
            canvas::Event::Mouse(ButtonReleased(mouse::Button::Left)) if drag.take().is_some()=>(Captured,None),
            _=>(Ignored,None)
        }
    }
    fn draw(&self,drag:&Self::State,renderer:&Renderer,_:&Theme,b:Rectangle,c:mouse::Cursor)->Vec<canvas::Geometry>{
        use creator_contracts::domain::{CameraShape as Shape,CameraMode};
        let mut f=canvas::Frame::new(renderer,b.size());
        let r=self.rect;
        let m=&self.camera;
        let project=|x:f64,y:f64|Point::new(r.x+r.width*x.clamp(0.,1.) as f32,r.y+r.height*y.clamp(0.,1.) as f32);
        let pts:Vec<_>=m.points.iter().map(|p|project(p[0] as f64/10000.,p[1] as f64/10000.)).collect();
        let stroke=canvas::Stroke::default().with_color(CYAN).with_width(2.);
        if let Some(&p)=pts.last() {
            if m.mode==CameraMode::Focus {
                if let Some(bounds)=self.outline {
                    let circle=m.shape==Shape::Circle;
                    let outline=if circle{canvas::Path::circle(p,bounds.width/2.)}
                        else{canvas::Path::rectangle(bounds.position(),bounds.size())};
                    let [a,b,c]=m.ink;
                    f.stroke(&outline,stroke.with_color(Color::from_rgb8(a,b,c)));
                    for x in [-0.5f32,0.,0.5] {
                        for y in [-0.5f32,0.,0.5] {
                            if x==0. && y==0. || circle && x*y!=0. {continue}
                            let h=Point::new(p.x+x*bounds.width,p.y+y*bounds.height);
                            if r.contains(h) {
                                f.fill(&canvas::Path::circle(h,5.),Color::BLACK);
                                f.fill(&canvas::Path::circle(h,3.5),Color::WHITE);
                            }
                        }
                    }
                }
                f.fill(&canvas::Path::circle(p,3.),CYAN);
                return vec![f.into_geometry()]
            }else{
                let depth=if m.mode==CameraMode::Parallax && pts.len()>1 {
                    creator_graphics::cc_093::plan_live_pan(&Default::default(),m,(r.width/r.height) as f64).ok()
                }else{None};
                if let Some(plan)=self.scan.as_deref().or(depth.as_ref()) {
                    let path=canvas::Path::new(|path|{
                        let first=&plan.legs[0];
                        path.move_to(project(first.2[0],first.3[0]));
                        for &(_,_,x,y) in &plan.legs {
                            for n in 1..=16 {
                                let t=n as f64/16.;
                                let eval=|[a,b,c,d]:[f64;4]|a+t*(b+t*(c+t*d));
                                path.line_to(project(eval(x),eval(y)));
                            }
                        }
                    });
                    f.stroke(&path,stroke.clone());
                } else if m.mode==CameraMode::KenBurns && pts.len()>1 {
                    // Keep the authored line visible even at 100% zoom, where
                    // there is no travel and the panel asks for more zoom.
                    let path=canvas::Path::new(|path|{
                        path.move_to(pts[0]);
                        for &point in &pts[1..] { path.line_to(point); }
                    });
                    f.stroke(&path,stroke.clone());
                }
                if drag.is_none() && pts.len()<64 && let Some(q)=c.position_in(b).filter(|q|r.contains(*q)){
                    f.stroke(&canvas::Path::line(p,q),stroke.with_color(CYAN.scale_alpha(0.65)));
                }
            }
            for (i,p) in pts.iter().enumerate(){
                f.fill(&canvas::Path::circle(*p,10.),CYAN);
                f.fill_text(canvas::Text{position:*p,content:(i+1).to_string(),size:12.into(),color:Color::BLACK,
                    horizontal_alignment:iced::alignment::Horizontal::Center,vertical_alignment:iced::alignment::Vertical::Center,..Default::default()});
            }
        }
        vec![f.into_geometry()]
    }
}

/// CC-53, CC-63, CC-78. A single inspector owns the nested navigation stack.
// CC-147 / CC-156. The transport owns the video picture. This transparent
// editing surface draws only cached handles and commits no timeline edits.
struct SceneStage {
    shape:Size,
    ghost:Option<[f32;2]>,
    image: w::image::Handle,
    // CC-95. Screen-space guide only. Rendered pixels come from the splice.
    canvas:Option<(u64,u64,[f32;4],f32,iced::Vector,bool)>,
    position: [i16;2],
    scale: u16,
}
impl SceneStage {
    fn rect(&self,size:Size)->Rectangle {
        if let Some((_,_,[x,y,w,h],zoom,pan,_))=self.canvas {
            let fitted=iced::ContentFit::Contain.fit(self.shape,size);
            let axis=|n:f32,extent:f32,available:f32,d:f32|{
                let limit=((extent*zoom-available)*0.5).max(0.);
                available*0.5+d.clamp(-limit,limit)+(n-0.5)*extent*zoom
            };
            return Rectangle{x:axis(x,fitted.width,size.width,pan.x),y:axis(y,fitted.height,size.height,pan.y),
                width:w*fitted.width*zoom,height:h*fitted.height*zoom};
        }
        let fraction=f32::from(self.scale)/100.;
        Rectangle {
            x:size.width*((1.-fraction)*0.5+f32::from(self.position[0])/100.),
            y:size.height*((1.-fraction)*0.5+f32::from(self.position[1])/100.),
            width:size.width*fraction,height:size.height*fraction,
        }
    }
}
impl canvas::Program<M> for SceneStage {
    type State=Option<(Point,[i16;2],u16,bool,Option<(u64,u64,[f32;4])>)>;
    fn mouse_interaction(&self,drag:&Self::State,bounds:Rectangle,cursor:mouse::Cursor)->mouse::Interaction {
        if let Some((_,_,_,resize,_))=drag {
            return if *resize {mouse::Interaction::ResizingDiagonallyDown}else{mouse::Interaction::Grabbing};
        }
        let rect=self.rect(bounds.size());
        if let Some(p)=cursor.position_in(bounds) {
            let dx=p.x-rect.center_x();
            let dy=p.y-rect.center_y();
            if (dx.abs()-rect.width/2.).abs()<12. && (dy.abs()-rect.height/2.).abs()<12. {
                return if dx*dy>=0. {mouse::Interaction::ResizingDiagonallyDown}else{mouse::Interaction::ResizingDiagonallyUp};
            }
            if rect.contains(p){return mouse::Interaction::Grab;}
        }
        mouse::Interaction::default()
    }
    fn update(&self,drag:&mut Self::State,event:canvas::Event,bounds:Rectangle,cursor:mouse::Cursor)
        ->(canvas::event::Status,Option<M>) {
        use canvas::event::Status::{Captured,Ignored};
        use mouse::Event::*;
        match event {
            canvas::Event::Mouse(ButtonPressed(mouse::Button::Left))=>{
                let Some(p)=cursor.position_in(bounds) else{return (Ignored,None)};
                let mode=self.mouse_interaction(&None,bounds,cursor);
                if mode==mouse::Interaction::default(){return (Ignored,None);}
                *drag=Some((p,self.position,self.scale,mode!=mouse::Interaction::Grab,self.canvas.map(|(id,rev,r,..)|(id,rev,r))));
                if let Some((id,rev,r,..))=self.canvas {return (Captured,Some(M::CanvasMove(id,rev,r,false)));}
                (Captured,None)
            }
            canvas::Event::Mouse(CursorMoved{position}) if drag.is_some()=>{
                let (start,mut offset,mut scale,resize,original)=drag.unwrap();
                if let Some((id,rev,[x,y,width,height]))=original {
                    use creator_contracts::domain::{ClipId,Region,Overlay,Drag,Revision,Rect,Point as Pt,Timestamp,Rate,TimeSpan};
                    let Some((now,revision,_,zoom,pan,_))=self.canvas else {return (Ignored,None)};
                    if (now,revision)!=(id,rev) {*drag=None;return (Ignored,None);}
                    let fit=iced::ContentFit::Contain.fit(self.shape,bounds.size());
                    let (w,h)=(fit.width*zoom,fit.height*zoom);
                    let offset=|n:f32,total:f32,d:f32| {
                        let limit=((n-total)*0.5).max(0.);
                        (total-n)*0.5+d.clamp(-limit,limit)
                    };
                    let viewport=Rect{origin:Pt{x:offset(w,bounds.width,pan.x),y:offset(h,bounds.height,pan.y)},width:w,height:h};
                    // The gesture is constant over the entire normalized interval.
                    let rate=Rate{numerator:1.try_into().unwrap(),denominator:1.try_into().unwrap()};
                    let at=Timestamp{ticks:0,rate};
                    let item=Overlay{id:ClipId(id.into()),layer:0,text:None,source:None,motion:vec![],
                        placement:Region{bounds:Rect{origin:Pt{x,y},width,height},range:TimeSpan{start:at,end_exclusive:Timestamp{ticks:1,rate}}}};
                    let gesture=Drag{start:Pt{x:start.x,y:start.y},end:Pt{x:position.x-bounds.x,y:position.y-bounds.y},anchor:at,revision:Revision(rev)};
                    let ctx=creator_contracts::TaskContext{revision:Some(revision),..Default::default()};
                    let Ok(result)=creator_graphics::cc_095::transform_canvas_overlay(&ctx,&item,&gesture,viewport) else {return (Captured,None)};
                    let b=result.placement.bounds;
                    return (Captured,Some(M::CanvasMove(id,rev,[b.origin.x,b.origin.y,b.width,b.height],false)));
                }
                let dx=(position.x-bounds.x-start.x)/bounds.width;
                let dy=(position.y-bounds.y-start.y)/bounds.height;
                if resize {
                    let sx=(start.x/bounds.width-0.5-f32::from(offset[0])/100.).signum();
                    let sy=(start.y/bounds.height-0.5-f32::from(offset[1])/100.).signum();
                    scale=(f32::from(scale)+100.*(sx*dx+sy*dy)).round().clamp(10.,200.) as u16;
                } else {
                    for (axis,d) in offset.iter_mut().zip([dx,dy]) {
                        let edge=(45.+f32::from(scale)*0.5).min(100.);
                        *axis=(f32::from(*axis)+100.*d).round().clamp(-edge,edge) as i16;
                    }
                }
                (Captured,Some(M::Scene(crate::SceneAction::Transform(offset,scale))))
            }
            canvas::Event::Keyboard(iced::keyboard::Event::KeyPressed{key:iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),..})=>{
                *drag=None;(Ignored,None)
            }
            canvas::Event::Mouse(ButtonReleased(mouse::Button::Left)) if drag.is_some()=>{
                if let Some((_,_,_,_,Some((id,rev,old))))=drag.take()
                    && let Some((now,revision,r,..))=self.canvas && (id,rev)==(now,revision) {
                    return (Captured,Some(if old==r {M::CanvasCancel}else{M::CanvasMove(id,rev,r,true)}));
                }
                (Captured,None)
            }
            _=>(Ignored,None),
        }
    }
    fn draw(&self,_:&Self::State,renderer:&Renderer,_:&Theme,b:Rectangle,_:mouse::Cursor)->Vec<canvas::Geometry>{
        let rect=self.rect(b.size());
        let screen=Rectangle::new(Point::ORIGIN,b.size());
        // The outer viewer stack clips the layer. Use the actual (potentially
        // off-canvas) rectangle so a cropped overlay never shifts inward.
        let mut pixels=canvas::Frame::new(renderer,b.size());
        let width=rect.width.max(rect.height*16./9.);
        let height=width*9./16.;
        if self.canvas.is_none(){pixels.draw_image(Rectangle{
            x:rect.center_x()-width*0.5,y:rect.center_y()-height*0.5,width,height
        },&self.image);}
        let mut guides=canvas::Frame::new(renderer,b.size());
        if self.canvas.is_some_and(|c|!c.5) {return vec![];}
        guides.with_clip(screen,|f|{
            if let Some([dx,dy])=self.ghost && let Some((_,_,_,z,..))=self.canvas {
                let size=iced::ContentFit::Contain.fit(self.shape,b.size());
                let delta=iced::Vector::new(dx*size.width*z,dy*size.height*z);
                let stroke=canvas::Stroke::default().with_color(Color::WHITE.scale_alpha(0.5)).with_width(1.5);
                f.stroke(&canvas::Path::rectangle(rect.position()+delta,rect.size()),stroke.clone());
                f.stroke(&canvas::Path::line(rect.center(),rect.center()+delta),stroke);
            }
            f.stroke(&canvas::Path::rectangle(rect.position(),rect.size()),canvas::Stroke::default().with_color(CYAN).with_width(2.));
            for x in [rect.x,rect.x+rect.width] {
                for y in [rect.y,rect.y+rect.height] {
                    let center=Point::new(x.clamp(5.,(b.width-5.).max(5.)),y.clamp(5.,(b.height-5.).max(5.)));
                    if (center.x-x).abs()<=5. && (center.y-y).abs()<=5. {
                        f.fill(&canvas::Path::circle(center,5.),CYAN);
                        f.fill(&canvas::Path::circle(center,3.),Color::WHITE);
                    }
                }
            }
        });
        vec![pixels.into_geometry(),guides.into_geometry()]
    }
}

fn inspector(e: &Editor, width: f32, height: f32, studio: bool) -> El<'_> {
    let space = (height * 0.035 - 4.5).clamp(6., 13.);
    let mut list = w::Column::new().spacing(space).width(Fill);
    let mut top = w::Row::new().spacing(3).align_y(Center);
    if !e.parents.is_empty() {
        top = top.push(tool("Back", M::Back, false, 24.));
    }
    top = top
        .push(
            pill(
                "Tools",
                M::Show(P::Tools),
                if e.panel != P::Export { 2 } else { 0 },
            )
            .width(Fill),
        )
        .push(
            pill(
                "Export",
                M::Show(P::Export),
                if e.panel == P::Export { 2 } else { 0 },
            )
            .width(Fill),
        )
        .push(tool("Close", M::Close, false, 25.));
    // CC-53 / CC-81. Retain exact half-open scope while browsing nested tools.
    let v = &e.viewer;
    // CC-81 / CC-83. A first imported video already has a visible
    // occurrence even before its first edit creates a stored sequence.
    let raw = loaded(e).filter(|a| e.session.splices.is_none() && a.inspected && a.duration_ms > 0)
        .and_then(|a| Some(creator_contracts::domain::Splice {
            id: 1, source: a.source_id.or_else(|| a.identity.map(|s| s.0))?,
            start: 0, offset: 0, len: i64::try_from(a.duration_ms).ok()?.checked_mul(48)?,
            lanes: u8::from(a.width > 0) | (u8::from(a.streams.iter().any(|s| s.kind == "audio")) << 1),
            gain: None, mix: None, source_len: None, track: None, paired_audio: None,
        }));
    let pieces = if v.sequence { e.session.splices.as_deref().map(Vec::as_slice).unwrap_or(&[]) }
        else { raw.as_slice() };
    let picked = pieces.iter().find(|p| Some(p.id) == v.piece);
    let interval = v.range.or_else(|| picked.map(|p| (p.start,p.start+p.len,p.lanes)));
    let time = |tick:i64| format!("{}.{:03}", clock((tick/48) as u64),tick/48%1000);
    let scope = if let Some((a,b,mask)) = interval {
        let name = if picked.is_some_and(|p| p.start==a && p.start+p.len==b && mask==p.lanes) { "This clip" }
            else if a == 0 && Some(b) == v.duration && mask == 7 { "Whole video" }
            else { "This moment" };
        format!("{name} · {}–{} · {:.3} s",time(a),time(b),(b-a) as f64 / 48_000.)
    } else if let Some(end) = v.duration.filter(|t| *t > v.position) {
        format!("At playhead · {} · {:.3} s proposed",time(v.position),(end-v.position).min(48_000) as f64 / 48_000.)
    } else { "Select a moment".into() };
    if matches!(e.panel, P::Chooser | P::More | P::Action(..)) {
        list = list.push(hint(scope));
    }
    if let Some((a,b,mask)) = v.range.filter(|_| v.sequence) {
        let mut selected = pieces.iter().filter(|p| p.start < b && p.start+p.len > a
            && (mask == 7 || (mask & p.lanes != 0 && p.track.unwrap_or_default() == v.range_track)));
        if let Some(first) = selected.next() {
            let mut gain = None;
            let mut mixed = false;
            let mut speed = false;
            let mut tracks = false;
            for p in std::iter::once(first).chain(selected) {
                tracks |= p.track != first.track || p.lanes != first.lanes;
                speed |= i128::from(p.source_len.unwrap_or(p.len)) * i128::from(first.len)
                    != i128::from(first.source_len.unwrap_or(first.len)) * i128::from(p.len);
                if p.lanes & mask & 2 != 0 {
                    let value = p.gain.unwrap_or(100);
                    mixed |= gain.replace(value).is_some_and(|old| old != value);
                }
            }
            if mixed { list = list.push(hint("Volume · Mixed")); }
            if speed { list = list.push(hint("Speed · Mixed")); }
            if tracks { list = list.push(hint("Layers · Mixed")); }
        }
    }
    match if studio {P::Action("Create animation","CC-147")}else{e.panel} {
        P::Tools => {
            let profile = [1024., 1600.].partition_point(|w| *w <= e.window_size.width);
            let mut extra_commands = None;
            if e.appearance.active.detailed[profile] {
                let tr=|label:&'static str|e.appearance.catalog.as_ref()
                    .and_then(|c|c.entries.iter().find(|(k,_)|k==label)).map_or(label,|v|v.1.as_str());
                list = list.spacing(space.min(8.)).push(text_input(tr("Search commands"), &e.tools_query)
                    .size(13).padding(6).on_input(M::CommandQuery));
                let mut commands = w::Column::new().spacing(space).width(Fill);
                let query=e.tools_query.trim().to_lowercase();
                let mut found=false;
                for (name,action) in [
                    ("Precision edits",open("Precision edits","CC-83")),
                    ("Transitions",open("Transitions","CC-89")),
                    ("Transcript",open("Transcript","CC-81")),
                    ("Record narration",open("Record narration","CC-119")),
                    ("Create animation",M::Scene(crate::SceneAction::OpenStudio)),
                    ("Insert clip",M::Show(P::Action("Insert clip","CC-85"))),
                    ("Add graphic",M::Upload("image")),
                    ("Add music",M::Upload("audio")),
                    ("More",M::Show(P::More)),
                ] {
                    if name=="Create animation" && query.is_empty(){continue}
                    let label=format!("{} {}",name,translate(name)).to_lowercase();
                    if query.split_whitespace().all(|word|label.contains(word)){
                        commands = commands.push(pill(name,action,1).width(Fill));
                        found=true;
                    }
                }
                if query.is_empty() {
                    extra_commands = Some(commands);
                } else if found {
                    list = list.push(commands);
                } else {
                    list = list.push(hint(tr("No matches")));
                }
            }
            let d = ((width - 42.) / 5.).min(39.);
            let mut elements = w::Row::new().spacing(0);
            for (name, id) in [
                ("Text", "CC-99"),
                ("Captions", "CC-112"),
                ("Graphic", "CC-95"),
                ("Shape", "CC-99"),
                ("Background", "CC-101"),
            ] {
                elements = elements.push(tool(name, open(name, id), false, d));
            }
            let mut pos = w::Row::new().spacing(6);
            for (s,x) in [("Focus left",-1), ("Focus center",0), ("Focus right",1)] {
                pos = pos.push(tool(s, M::Scene(crate::SceneAction::AlignGraphic(x)), e.scene.graphic_align==x, d));
            }
            let mut ratios = w::Row::new().spacing(3);
            for s in ["16:9", "9:16", "1:1", "4:5"] {
                ratios = ratios.push(
                    button(container(text(s).size(11)).center_x(Fill))
                        .padding([8, 1])
                        .width(Fill)
                        .style(move |t, status| style(t, if e.export.aspect==s {2} else {1}, status))
                        .on_press_maybe((!e.export.busy).then_some(M::Export(crate::export::Msg::Select("aspect",s)))),
                );
            }
            let swatch =
                |name: &'static str, color: Color, value: &'static str, code: &'static str| {
                    button(
                        row![
                            container(Space::new(20, 20)).style(move |t| face(
                                if mono(t) && color == DEEP {
                                    Color::BLACK
                                } else {
                                    color
                                },
                                if mono(t) { EDGE } else { LINE },
                                5.,
                                1.
                            )),
                            text(name).size(12),
                            horizontal_space(),
                            hint(value)
                        ]
                        .spacing(7)
                        .align_y(Center),
                    )
                    .width(Fill)
                    .padding(8)
                    .style(|t, s| button::Style {
                        border: style(t, 1, s).border.rounded(9),
                        ..style(t, 1, s)
                    })
                    .on_press(open(name, code))
                };
            list = list
                .push(hint("Add elements"))
                .push(container(elements).center_x(Fill).padding(2).style(quiet))
                .push(pill("Create animation",M::Scene(crate::SceneAction::OpenStudio),1).width(Fill))
                .push(hint("New graphic position"))
                .push(pos)
                .push(hint("Export aspect"))
                .push(ratios)
                .push(swatch("Background", DEEP, "Viewer", "CC-101"))
                .push(swatch("Stroke", INK, "Graphic", "CC-96"))
                .push_maybe(extra_commands);
        }
        P::Chooser | P::More => {
            // CC-53.03–04. Display the actual selection rather than silently
            // treating an empty range as Whole Video. Times are 48 kHz ticks.
            let actions = if e.panel == P::More {
                [
                    ("Pan across", "CC-93"),
                    ("Picture in picture", "CC-104"),
                    ("Insert clip", "CC-85"),
                    ("Add graphic", "CC-99"),
                    ("Pointer", "CC-90"),
                    ("Advanced", "CC-205"),
                ]
            } else {
                [
                    ("Focus here", "CC-92"),
                    ("Add impact", "CC-127"),
                    ("Add music", "CC-128"),
                    ("Captions", "CC-112"),
                    ("Clean up", "CC-117"),
                    ("More", "CC-53"),
                ]
            };
            list = list
                .push(title("Choose an action"));
            // CC-55.05. Numeric fields edit the same temporary position
            // and selection as pointer input. No project write on typing.
            if e.panel == P::Chooser && !e.viewer.playing
                && let Some(duration) = e.viewer.duration.filter(|d| *d > 0)
            {
                let position = e.viewer.position;
                let (lo,hi,_) = v.range.unwrap_or((position,position,7));
                let position_ms = (position / 48).to_string();
                let start_ms = v.range_fields[0].clone().unwrap_or_else(|| (lo/48).to_string());
                let end_ms = v.range_fields[1].clone().unwrap_or_else(|| (hi/48).to_string());
                let ticks = |s: &str| s.trim().parse::<i64>().ok()
                    .filter(|n| *n >= 0).and_then(|n| n.checked_mul(48));
                list = list.push(hint("Playhead · milliseconds"))
                    .push(locate!(e, "position", text_input("Position", &position_ms).font(iced::Font::MONOSPACE).id("timeline-position")
                        .on_input(move |s| M::Scrub(ticks(&s).filter(|t| *t < duration).unwrap_or(position)))
                        .size(13).padding(6)))
                    .push(hint(if v.range.is_none_or(|r| r.2 == 7) { "All layers · ms" } else { "Selected layer · ms" }))
                    .push(row![hint("From").width(Fill), hint("To").width(Fill)].spacing(4))
                    .push(row![
                        text_input("From", &start_ms).font(iced::Font::MONOSPACE).id("timeline-start").size(13).padding(6)
                            .on_input(|s| M::RangeField(0,s)).on_submit(M::ApplyRange),
                        text_input("To", &end_ms).font(iced::Font::MONOSPACE).id("timeline-end").size(13).padding(6)
                            .on_input(|s| M::RangeField(1,s)).on_submit(M::ApplyRange)
                    ].spacing(4))
                    .push(pill("Select range", M::ApplyRange, 2).width(Fill))
                    .push(pill("Whole video", M::SetSelection(0,duration,7,0), 1).width(Fill))
                    .push(pill("Precision edits", open("Precision edits","CC-83"),1).width(Fill));
                // CC-61.02. Keep the same bounded playback action available
                // after tips are dismissed, including with the media pane closed.
                if v.selection_revision == Some(e.media_revision)
                    && v.range.is_some_and(|(a,b,_)| a >= 0 && a < b && b <= duration)
                {
                    list = list.push(pill("Preview selection", M::PreviewSelection, 1)
                        .on_press_maybe((!e.busy).then_some(M::PreviewSelection)).width(Fill));
                }
                if !e.session.transcript.is_empty() {
                    list = list.push(pill("Transcript",open("Transcript","CC-81"),1).width(Fill));
                }
            }
            list=list.push(pill("Shot suggestions",open("Shot suggestions","CC-142"),1).width(Fill));
            for (s, id) in actions {
                list = list.push(
                    pill(
                        s,
                        if s == "More" {
                            M::Show(P::More)
                        } else if s == "Add graphic" { M::Upload("image")
                        } else if s == "Add music" { M::Upload("audio")
                        } else if s == "Insert clip" { M::Show(P::Action("Insert clip","CC-85"))
                        } else {
                            open(s, id)
                        },
                        1,
                    )
                    .width(Fill),
                );
            }
        }
        P::Action("Shot suggestions","CC-142") => {
            let level=e.perf.sensitivity.unwrap_or(60);
            list=list.push(title("Shot suggestions"))
                .push(hint("Review scene changes without cutting picture or speech."))
                .push(hint(format!("Sensitivity · {level}%")))
                .push(w::slider(0u8..=100,level,M::ShotSensitivity));
            let item=if v.sequence {
                picked.filter(|p|p.lanes&1!=0).or_else(||pieces.iter().find(|p|
                    p.lanes&1!=0 && p.start<=v.position && v.position<p.start+p.len))
                    .and_then(|p| {
                        let asset=e.session.items.get(*e.session.source_index.get(&p.source)?)?;
                        Some((asset.identity?.0,p.offset,p.source_len.unwrap_or(p.len),p.start,p.len))
                    })
            } else {
                loaded(e).filter(|a|a.width>0).and_then(|a| {
                    let len=i64::try_from(a.duration_ms).ok()?.checked_mul(48)?;
                    Some((a.identity?.0,0,len,0,len))
                })
            };
            if let Some((id,offset,span,start,len))=item.filter(|i|i.2>0 && i.4>0) {
                if let Some(all)=e.perf.shots.get(&id) {
                    let ticks=|us:u64| ((i128::from(us)*48+500)/1000) as i64;
                    let lo=all.partition_point(|s|ticks(s.0)<offset);
                    let hi=all.partition_point(|s|ticks(s.0)<offset.saturating_add(span));
                    let shots=&all[lo..hi];
                    let cursor=shots.partition_point(|s|s.0<e.perf.shot_time.unwrap_or(0));
                    let eligible=|s:&&(u64,u8)|s.1<=level;
                    if let Some(&(us,_))=shots[cursor..].iter().find(eligible)
                        .or_else(||shots[..cursor].iter().find(eligible)) {
                        let index=shots.partition_point(|s|s.0<us);
                        let at=|us| start+((i128::from(ticks(us)-offset)*i128::from(len))/i128::from(span)) as i64;
                        let prev=shots[..index].iter().rev().chain(shots[index..].iter().rev()).find(eligible);
                        let next=shots[index+1..].iter().chain(shots[..=index].iter()).find(eligible);
                        let status=match e.session.shots.binary_search_by_key(&(id,us),|s|(s.0,s.1)) {
                            Ok(i) if e.session.shots[i].2=>"Approved",
                            Ok(_)=>"Rejected",
                            Err(_)=>"Awaiting review",
                        };
                        list=list.push(hint(format!("{} · {status}",time(at(us)))))
                            .push(pill("Show frame",M::ShotTime(us,at(us)),2).width(Fill));
                        if let (Some(&(a,_)),Some(&(b,_)))=(prev,next) && a!=us {
                            list=list.push(row![pill("Previous",M::ShotTime(a,at(a)),1).width(Fill),
                                pill("Next",M::ShotTime(b,at(b)),1).width(Fill)].spacing(5));
                        }
                        list=list.push(row![pill("Approve",M::ShotDecision(id,us,true,e.media_revision),2).width(Fill),
                            pill("Reject",M::ShotDecision(id,us,false,e.media_revision),1).width(Fill)].spacing(5));
                    } else {list=list.push(hint("No peaks in this clip at this sensitivity."));}
                } else if e.perf.failed {
                    list=list.push(hint(e.perf.note.clone())).push(pill("Retry analysis",M::Performance(Perf::Retry),1));
                } else {list=list.push(hint("Waiting for video analysis. You can keep editing."));}
            } else {list=list.push(hint("Select a video clip or move the playhead over video."));}
        }
        P::Record => {
            use crate::recording::Action as A;
            use creator_ipc::capture::{Control as C, Corner, Update};
            let r = &e.recorder;
            let command = |c| M::Record(A::Command(c));
            if let Some(note)=&r.previous_schedule {
                list=list.push(hint(note));
            }
            if !r.allowed[3] {
                list = list.push(hint("Screen recording is blocked."))
                    .push(pill("Manage access", M::Show(P::Record), 2).width(Fill));
            } else if let Some(status) = &r.status {
                top = row![title("Record screen")].align_y(Center);
                let pending = r.pending.is_some();
                let end = |label, c| pill(label, command(c), 1).width(Fill)
                    .on_press_maybe((!pending).then_some(command(c)));
                match status {
                    Update::Waiting(note) => {
                        list = list.push(hint(note)).push(end("Cancel", C::Cancel));
                    }
                    Update::Preview {width, height, free_mb,..} => {
                        if r.scheduled.is_none() {
                            list = list.push(pill("Start recording", command(C::Start), 2)
                                .width(Fill).on_press_maybe((!pending).then_some(command(C::Start))))
                                .push(title("Schedule a recording"))
                                .push(hint("Local time · 24-hour clock. Keep this window focused until recording starts."))
                                .push(text_input("YYYY-MM-DD HH:MM",&r.planned_time).on_input(|v|M::Record(A::PlannedTime(v))).padding(7))
                                .push(text_input("Duration in minutes",&r.minutes).on_input(|v|M::Record(A::Minutes(v))).padding(7))
                                .push(pill("Schedule this preview",M::Record(A::Schedule),1).width(Fill));
                        }
                        if !r.schedule_note.is_empty(){list=list.push(hint(&r.schedule_note));}
                        list = list
                            .push(end("Cancel preview", C::Cancel))
                            .push(hint(format!("{width} × {height}   ·   {} fps", if r.fps60 {60} else {30})))
                            .push(hint(format!("{:.1} GB free", *free_mb as f64 / 1024.)))
                            .push(hint("Preview stays live. Choose another window or move the editor off the captured display to avoid a repeating image."));
                        if r.enabled[2] || r.enabled[0] {
                            list = list.push(hint("The shared MP4 includes the selected effects and audio. Raw inputs stay local."));
                        }
                    }
                    Update::Countdown(n) => {
                        list = list.push(title("Get ready")).push(text(n.to_string()).size(34))
                            .push(end("Cancel", C::Cancel));
                    }
                    Update::Live { millis, paused, camera_gap, missed_frames, free_mb, overloaded,.. } => {
                        if *overloaded {list=list.push(hint("Capture overload. Close other demanding apps."));}
                        if *free_mb<1024 {list=list.push(hint("Low disk space. Stop and save soon."));}
                        list=list.push(hint(format!("{:.1} GB free",*free_mb as f64/1024.)));
                        if *missed_frames>0 {list=list.push(hint(format!("Capture fell behind · {missed_frames} frame intervals skipped.")));}
                        let (label, c) = if *paused { ("Resume", C::Resume) } else { ("Pause", C::Pause) };
                        list = list.push(title(if *paused {"Paused"} else {"Recording"}))
                            .push(text(format!("{:02}:{:02}:{:02}", millis/3600000, millis/60000%60, millis/1000%60)).font(iced::Font::MONOSPACE).size(24))
                            .push(pill("Stop and save",command(C::Stop),2).width(Fill)
                                .on_press_maybe((!pending).then_some(command(C::Stop))))
                            .push(end(label,c));
                        if *camera_gap {list=list.push(hint("Webcam disconnected. Screen recording continues."));}
                    }
                    Update::Finalizing => list = list.push(hint("Finishing video and checking audio…")),
                    _ => {}
                }
                if r.check.is_none() && matches!(status,Update::Preview{..}|Update::Live{..})
                    && r.notes.lines().any(|line| !line.trim().is_empty()) {
                    use creator_contracts::domain::{Point,Rect};
                    let excluded=matches!(status,Update::Preview{controller_excluded:true,..}
                        |Update::Live{controller_excluded:true,..});
                    if !excluded {
                        list=list.push(hint("Notes hidden because the editor may be captured."));
                    } else if let Ok(view)=creator_capture_api::cc_079::prepare_private_presenter_notes(
                        &Default::default(),false,&r.notes.text(),Rect{origin:Point{x:0.,y:0.},width,height})
                        && let Some(notes)=view.presenter_notes {
                        list=list.push(title("Private notes"))
                            .push(scroll_area(text(notes).size(14)).height(view.viewport.height));
                    }
                }
                if r.enabled[0] && r.mic_silent_since.is_some_and(|at| at.elapsed().as_secs() >= 2) {
                    list = list.push(text("No microphone signal. Check the system mute, headset switch and selected input.")
                        .color(Color::from_rgb8(255,180,84)));
                }
                for (i, label) in ["Microphone","Computer sound"].into_iter().enumerate(){
                    if r.enabled[i] {
                        list = list.push(hint(if r.peaks[i]>0.0001 {label.to_owned()} else {format!("{label} · silent")}))
                            .push(w::progress_bar(0.0..=1.0, r.peaks[i].sqrt()).height(5));
                    }
                }
                if r.enabled[2] {list=list.push(hint("Webcam · picture-in-picture"));}
            } else {
                let chooser = |devices: &[(String,String)], index:usize| {
                    let labels: Vec<_> = devices.iter().enumerate().map(|(i,(_,label))|format!("{}. {}",i+1,label)).collect();
                    let current=labels.get(r.selected[index]).cloned();
                    w::pick_list(labels,current,move |label:String| {
                        let i=label.split('.').next().and_then(|n|n.parse::<usize>().ok()).unwrap_or(1);
                        M::Record(A::Select(index,i.saturating_sub(1)))
                    }).text_shaping(Shaping::Advanced).text_size(12).width(Fill).padding(7)
                };
                list=list.push(title("Record screen"));
                if !r.note.is_empty(){list=list.push(hint(&r.note));}
                if r.scanning {list=list.push(hint("Finding displays and devices…"));}
                else if !r.sources.screens.is_empty() {
                    list=list.push(chooser(&r.sources.screens,0));
                    for (i,(label,devices)) in [
                        ("Microphone",&r.sources.microphones),("Computer sound",&r.sources.outputs),
                        ("Webcam · PiP",&r.sources.cameras)
                    ].into_iter().enumerate(){
                        let checked=r.enabled[i];
                        let control=checkbox(label,checked)
                            .on_toggle_maybe((!devices.is_empty()).then_some(move|v|M::Record(A::Enable(i,v))))
                            .size(17).text_size(13)
                            .icon(w::checkbox::Icon{font:super::UI_FONT,code_point:' ',size:None,line_height:Default::default(),shaping:Default::default()});
                        let mut field=stack![control];
                        if checked{
                            field=field.push(container(glyph("Check").width(15).height(15)).center_x(17).center_y(Fill));
                        }
                        list=list.push(field);
                        if checked {list=list.push(chooser(devices,i+1));}
                        else if !r.allowed[i]{list=list.push(hint("Blocked in Security"));}
                        else if devices.is_empty(){list=list.push(hint("No device detected"));}
                    }
                    if r.enabled[2]{
                        list=list.push(hint("Camera position"));
                        for pair in [[("Top left",Corner::TopLeft),("Top right",Corner::TopRight)],
                                     [("Lower left",Corner::BottomLeft),("Lower right",Corner::BottomRight)]]{
                            let mut corners=w::Row::new().spacing(3);
                            for (name,corner) in pair{
                                corners=corners.push(pill(name,M::Record(A::Position(corner)),if r.corner==corner{2}else{1}).width(Fill));
                            }
                            list=list.push(corners);
                        }
                    }
                    list=list.push(row![
                        pill("30 fps",M::Record(A::Fps(false)),if r.fps60{1}else{2}).width(Fill),
                        pill("60 fps",M::Record(A::Fps(true)),if r.fps60{2}else{1}).width(Fill)
                    ].spacing(4)).push(hint("Countdown"));
                    if cfg!(target_os="linux"){
                        list=list.push(checkbox("Save pointer positions",r.pointer_metadata)
                            .on_toggle(|on|M::Record(A::PointerMetadata(on))))
                            .push(hint("Separate cursor data may leave the video without a visible arrow. Embedded pointers stay in the video. Clicks are not recorded."));
                    } else {
                        list=list.push(hint("The pointer is embedded. Click data is unavailable."));
                    }
                    let mut delay=w::Row::new().spacing(4);
                    for (label,secs) in [("Off",0),("3 s",3),("5 s",5)]{
                        delay=delay.push(pill(label,M::Record(A::Delay(secs)),if r.countdown.unwrap_or(3)==secs{2}else{1}).width(Fill));
                    }
                    list=list.push(delay).push(hint(r.folder.as_ref().map(|p|p.display().to_string())
                        .unwrap_or_else(||"Local working files · HD video included in the project".into())))
                        .push(pill("Change working folder",M::Record(A::Folder),1).width(Fill));
                }
                if !r.scanning{list=list.push(pill("Refresh devices",M::Record(A::Refresh),1).width(Fill));}
                use creator_contracts::domain::{Rect,Point};
                let area=Rect{origin:Point{x:0.,y:0.},width,height};
                if let Ok(view)=creator_capture_api::cc_079::prepare_private_presenter_notes(
                    &Default::default(),r.commands.is_some() || r.status.is_some(),&r.notes.text(),area)
                    && view.presenter_notes.is_some() {
                list=list.push(title("Private preparation"))
                    .push(hint("Notes stay in this session. During capture they appear only when the editor is excluded."))
                    .push(w::text_editor(&r.notes).placeholder(translate("Presenter notes…")).height(view.viewport.height)
                        .on_action(|a|M::Record(A::Notes(a))));
                for (i,item) in ["Close private windows","Check microphone and camera","Review the sharing area"].into_iter().enumerate(){
                    list=list.push(checkbox(item,r.prepared[i]).on_toggle(move |on|M::Record(A::Prepared(i,on))));
                }
                }
                list = list.push(hint("Manage recording access in Settings → Security."));
                if !r.sources.screens.is_empty() && !r.scanning{
                    return container(column![
                        top,scroll_area(list.padding(iced::Padding::new(0.).right(7))).height(Fill),
                        row![
                            pill("Preview",M::Record(A::Preview),1).width(Fill),
                            pill("Start recording",M::Record(A::Start),2).width(iced::Length::FillPortion(2))
                        ].spacing(6)
                    ].spacing(10)).padding(13).width(width).height(height).style(panel).into();
                }
            }
        }
        P::Export => {
            list = list.push(export_page::view(e));
        }
        P::Action("Record narration", "CC-119") => {
            use crate::recording::Action as A;
            use creator_ipc::capture::{Check, Control, Update};
            let r = &e.recorder;
            let at = if r.commands.is_some() {
                r.narration_at.unwrap_or_default()
            } else {
                e.viewer.position
            }.max(0) as u64 / 48;
            list = list.push(title("Record narration"))
                .push(hint(format!("Narration  ·  Start at {}.{:03}", clock(at), at % 1000)));
            if let Some(status) = &r.status {
                top = w::Row::new();
                if r.pending.is_some() || matches!(status, Update::Finalizing) {
                    list = list.push(hint("Finishing narration…"));
                } else {
                    if let Update::Live { millis, .. } = status {
                        list = list.push(text(format!("Recording  ·  {}", clock(*millis))).font(iced::Font::MONOSPACE).size(18))
                            .push(hint(if r.peaks[0] > 0.0001 { "Microphone" } else { "Microphone · silent" }))
                            .push(w::progress_bar(0.0..=1.0, r.peaks[0].sqrt()).height(6))
                            .push(pill("Stop and add", M::Record(A::Command(Control::Stop)), 2).width(Fill));
                    } else {
                        list = list.push(hint("Connecting to microphone…"));
                    }
                    list = list.push(pill("Discard", M::Record(A::Command(Control::Cancel)), 1).width(Fill));
                    if r.mic_silent_since.is_some_and(|t| t.elapsed() >= std::time::Duration::from_secs(1)) {
                        let mic = r.sources.microphones.get(r.selected[1])
                            .map(|(_, name)| name.as_str()).unwrap_or("the selected microphone");
                        list = list.push(text(format!("No audible signal from {mic}. Check mute or choose another microphone."))
                            .size(14).color(iced::Color::from_rgb8(255, 191, 115)));
                    }
                }
            } else if e.busy {
                list = list.push(hint("Updating timeline…"));
            } else {
                if !r.note.is_empty() { list = list.push(hint(&r.note)); }
                if !r.allowed[0] {
                    list = list.push(pill("Allow microphone", M::Record(A::Access(0, true)), 2).width(Fill));
                } else if r.scanning {
                    list = list.push(hint("Finding microphones…"));
                } else {
                    let labels: Vec<_> = r.sources.microphones.iter().enumerate()
                        .map(|(i, (_, name))| format!("{}. {}", i + 1, name)).collect();
                    if labels.is_empty() {
                        list = list.push(hint("Connect a microphone and refresh."));
                    } else {
                        let current = labels.get(r.selected[1]).cloned();
                        list = list.push(w::pick_list(labels, current, |label: String| {
                            let i = label.split('.').next().and_then(|s| s.parse::<usize>().ok()).unwrap_or(1);
                            M::Record(A::Select(1, i.saturating_sub(1)))
                        }).text_shaping(Shaping::Advanced).text_size(12).width(Fill).padding(7))
                        .push(pill("Start narration", M::Record(A::Test(Check::Narration)), 2).width(Fill))
                        .push(hint("Stop and add replaces overlapping narration. Undo restores it."));
                    }
                    list = list.push(pill("Refresh devices", M::Record(A::Refresh), 1).width(Fill));
                }
            }
        }
        P::Action("Combine", "CC-119") => {
            // CC-41. Subrole names come from the editable layer labels.
            list = list.push(title("Audio routing · 48 kHz stereo"))
                .push(hint("Only Narration lowers Music. Choose Audio for system sound or to keep a voice out of the trigger."));
            let tracks=e.session.splices.iter().flat_map(|v|v.iter()).filter(|p|p.lanes&2!=0)
                .map(|p|p.track.unwrap_or_default()).collect::<std::collections::BTreeSet<_>>();
            for &(id,ref name,kind) in e.session.rows.iter().filter(|(id,_,_)|*id>=2 && tracks.contains(&((*id-2) as u32))) {
                let track=(id-2) as u32;
                let (role,clean)=e.session.buses.get(&track).map_or((kind,false),|(r,c)|(r.as_str(),*c));
                let selected=role.to_owned();
                list=list.push(text(name.as_str()).size(14))
                    .push(pick_list(["Audio","Narration","Music","Effects"],Some(role),move|v|M::AudioBus(track,v.into(),clean)).width(Fill))
                    .push(checkbox("Remove low rumble",clean).on_toggle(move|on|M::AudioBus(track,selected.clone(),on)));
            }
            if e.stem_context.is_some() {
                list = list.push(hint("Exporting the original mix in the background. You can keep editing."))
                    .push(pill("Cancel stem export", M::CancelStems, 1).width(Fill));
            } else if !tracks.is_empty(){
                list=list.push(pill("Export pre-master stems",M::ExportStems,2).width(Fill))
                    .push(hint("One float WAV per layer. Mix once at unity, then limit the sum.")).push(w::horizontal_rule(1));
            }
            list = list.push(title("Combine layers"));
            let v = &e.viewer;
            if !v.sequence {
                list = list.push(hint("Add two audio layers or select video and audio together."));
                if e.session.splices.is_some() {
                    list = list.push(pill("Timeline", M::Sequence, 1));
                }
            } else {
                let clip = e
                    .session
                    .splices
                    .iter()
                    .flat_map(|s| s.iter())
                    .find(|p| Some(p.id) == v.piece);
                let whole = v.range.is_none() && clip.is_none() && v.start == 0 && v.end == 0;
                let (start, end) = v
                    .range
                    .map(|(a, b, _)| (a, b))
                    .or_else(|| clip.map(|p| (p.start, p.start + p.len)))
                    .unwrap_or((v.start, if v.end > 0 { v.end } else { v.duration.unwrap_or(0) }));
                let time = |t: i64| format!("{}.{:03}", clock((t / 48) as u64), (t / 48) % 1000);
                let scope = if whole {
                    "Full tracks"
                } else if clip.is_some() {
                    "Clip range"
                } else {
                    "Selection"
                };
                list = list
                    .push(hint(format!("{scope}  ·  {}", time(end - start))))
                    .push(hint(format!("{} – {}", time(start), time(end))));
                let mut counts = std::collections::BTreeMap::<u64, usize>::new();
                for p in e
                    .session
                    .splices
                    .iter()
                    .flat_map(|s| s.iter())
                    .filter(|p| p.start < end && p.start + p.len > start)
                {
                    for (mask, base) in [(1, 1), (2, 2), (4, 0)] {
                        if p.lanes & mask != 0 {
                            let row = p.track.map_or(base, |t| 2 + u64::from(t));
                            *counts.entry(row).or_default() += 1;
                        }
                    }
                }
                let mut checked = 0;
                let mut mask = 0;
                for &(track, ref name, kind) in e.session.rows.iter() {
                    let Some(&count) = counts.get(&track) else {
                        continue;
                    };
                    let selected = e.layers.contains(&track);
                    if selected {
                        checked += 1;
                        mask |= match kind {
                            "Video" => 1,
                            "Graphics" => 4,
                            _ => 2,
                        };
                    }
                    list = list.push(
                        checkbox(
                            format!("{name}  ·  {count} {}", if count == 1 { "clip" } else { "clips" }),
                            selected,
                        )
                        .on_toggle(move |on| M::ToggleLayer(track, on))
                        .size(17)
                        .text_size(14),
                    );
                }
                if e.busy {
                    list = list.push(hint("Updating timeline…"));
                } else if mask & 3 == 3 {
                    list = list.push(hint("One MP4 with the checked picture, graphics and sound. Undo restores the layers."))
                        .push(pill("Combine into MP4",M::Combine,2).width(Fill));
                } else if mask == 2 && checked >= 2 {
                    list = list
                        .push(hint("One lossless stereo clip. Undo restores the layers."))
                        .push(pill("Combine audio", M::Combine, 2).width(Fill));
                } else {
                    list = list.push(hint("Select video and audio for an MP4, optionally with graphics. For audio only, select two or more sound layers."));
                }
            }
        }
        P::Action("Transcript", "CC-81") => {
            list = list.push(title("Select spoken words"));
            // Source words can occur repeatedly or be partially trimmed.
            for p in pieces.iter().filter(|p| p.lanes & 2 != 0) {
                let span = p.source_len.unwrap_or(p.len);
                let map = |t: i64| p.start + (i128::from(t-p.offset)*i128::from(p.len)/i128::from(span)) as i64;
                for (id, word, a, b) in e.session.transcript.iter() {
                    if *id != p.source || *a >= p.offset+span || *b <= p.offset { continue; }
                    let lo = map((*a).max(p.offset));
                    let hi = map((*b).min(p.offset+span));
                    if lo >= hi { continue; }
                    let (from,to) = v.range.map_or((lo,hi), |(a,b,_)| (a.min(lo),b.max(hi)));
                    list = list.push(row![button(text(format!("{}  {}", time(lo),word)).size(12))
                        .width(Fill).on_press(M::SetSelection(lo,hi,7,0)),
                        pill("+",M::SetSelection(from,to,7,0),1)].spacing(4));
                }
            }
        }
        P::Action("Transitions","CC-89") => {
            use creator_contracts::domain::{Transition,TransitionStyle::*};
            let gallery = &*super::icons::TRANSITIONS;
            let name = |kind| match kind {
                FadeIn=>"Fade In", FadeOut=>"Fade Out", JCut=>"J-Cut", LCut=>"L-Cut",
                _=>gallery.iter().find(|(k,..)|*k==kind).map_or("Transition",|entry|entry.1)
            };
            let row=|id|pieces.iter().find(|p|p.id==id).map(|p|(p.lanes&5,p.track.unwrap_or_default()));
            let scope=interval.filter(|r|r.2!=7).map(|(_,_,mask)|(mask&5,if v.range.is_some() {
                v.range_track
            } else {picked.and_then(|p|p.track).unwrap_or_default()}));
            let current=e.session.transitions.iter().find(|t|interval.map_or(
                t.start<=v.position && v.position<t.end, |(a,b,_)| t.start==a && t.end==b)
                && (scope.is_none() || row(t.left)==scope && row(t.right)==scope));
            let select = |t:&Transition,a,b| {
                match (row(t.left),row(t.right)) {
                    (Some(left),Some(right)) if left==right=>M::SetSelection(a,b,left.0,left.1),
                    _=>M::SetSelection(a,b,7,0),
                }
            };
            let choice=e.transition_style.or(current.map(|t|t.style));
            let selection=interval.or_else(||current.map(|t|(t.start,t.end,7)));
            let plan = selection.ok_or("Select a cut on Graphics, Video or the ruler.")
                .and_then(|(a,b,mask)| {
                    if mask&5==0 {return Err("Select a cut on Graphics, Video or the ruler.");}
                    creator_timeline::cc_089::plan_cut_transition(pieces,(a,b),scope,current,choice.unwrap_or(CrossFade),
                        |p|e.session.items.iter().find(|a|a.source_id.or_else(||a.identity.map(|i|i.0))==Some(p.source))
                            .filter(|a|a.inspected && a.unavailable.is_none())
                            .map(|a|(a.duration_ms as i64).saturating_mul(48)))
                });
            // Keep click feedback in view even at the bottom of the gallery.
            let mut header=column![top,title("Scene transitions")].spacing(4);
            let mut controls = w::Column::new().spacing(6);
            // An older full-frame Manim placement can be promoted explicitly.
            // Keep genuine overlays, still images and transformed clips intact.
            if let Some(clip)=pieces.iter().find(|p| p.lanes==4
                && e.session.scene_placements.get(&p.id).is_some_and(|(_,x,y,scale,target)|
                    (*x,*y,*scale,*target)==(0,0,100,None))
                && interval.map_or_else(||p.start<=v.position && v.position<p.start+p.len,
                    |(a,b,mask)| (mask==7 || mask==4 && p.track.unwrap_or_default()==v.range_track
                        || picked.is_some_and(|sel|sel.id==p.id)) && p.start<b && p.start+p.len>a))
            {
                header=header.push(hint("This animation is on Graphics. You can also move it to Video."))
                    .push(pill("Move animation to Video",M::AnimationToVideo(clip.id,e.media_revision),2)
                        .on_press_maybe((!e.busy && !e.export.busy).then_some(M::AnimationToVideo(clip.id,e.media_revision))).width(Fill));
            }
            if let Some(style)=choice {
                let modes:&[(creator_contracts::domain::TransitionStyle,&'static str)] = match style {
                    Fade|FadeIn|FadeOut=>&[(FadeIn,"In"),(FadeOut,"Out"),(Fade,"Out / In")],
                    JCut|LCut=>&[(JCut,"J-Cut"),(LCut,"L-Cut")],
                    _=>&[],
                };
                if modes.is_empty() {
                    controls=controls.push(text(name(style)).size(14).color(Color::from_rgb8(67,211,249)));
                } else {
                    let mut options=w::Row::new().spacing(4);
                    for &(kind,label) in modes {
                        options=options.push(pill(label,M::ChooseTransition(kind),if style==kind {2}else{1}).width(Fill));
                    }
                    controls=controls.push(options);
                }
            }
            match plan {
                Err(why)=>{
                    header=header.push(if let Some(style)=choice {
                        text(format!("{} · {why}",name(style))).size(12).color(iced::color!(0xffbb81))
                    } else {hint(why)});
                },
                Ok((t,_,shorter))=>{
                    let seconds=(t.end-t.start) as f64/48000.;
                    let preview=v.audition.is_some_and(|(plan,revision,_)|plan==t && revision==e.media_revision);
                    let pending=preview && current!=Some(&t);
                    let feedback = if e.queued_transition.is_some() && e.transition_style.is_some() {
                        format!("{} · Will play after saving", name(t.style))
                    } else if e.file_operation==Some("transition-edit") {
                        format!("Applying {}…",name(t.style))
                    } else if !preview && e.transition_style.is_some() && current!=Some(&t) && !e.info.is_empty() {
                        e.info.clone()
                    } else if (preview || current.is_some()) && !v.playing && let Some(reason)=v.status
                        && !matches!(reason,"Scrubbing…"|"Buffering…"|"Video gap") {
                        format!("{} · {reason}",name(t.style))
                    } else if preview || current.is_some() {
                        let status=if !preview && current.is_some_and(|x|x.bypass) {"Off".to_owned()}
                            else if v.playing && v.status==Some("Buffering…") {
                                if let Some((_,_,digest,needed))=v.warming_review
                                    && let Some(slot)=e.perf.chunks.get(&digest) {
                                    let ready=slot.ready.load(std::sync::atomic::Ordering::Acquire);
                                    format!("Preparing preview · {} / {needed} parts",ready.min(needed))
                                } else {"Buffering…".to_owned()}
                            }
                            else if v.playing && (t.start..t.end).contains(&v.position) {
                                format!("Playing {:.1} / {seconds:.1} s",(v.position-t.start) as f64/48000.)
                            } else if pending {format!("Preview · {seconds:.2} s")}
                            else {format!("Applied · {seconds:.2} s")};
                        format!("{} · {status}",name(t.style))
                    } else {
                        let scope=if v.range.is_none() && picked.is_some() {"Entire clip · "} else {""};
                        format!("{scope}{} – {}  ·  {seconds:.2} s",time(t.start),time(t.end))
                    };
                    header=header.push(hint(feedback));
                    if pending {
                        let apply=M::SaveTransition(t,e.media_revision,false);
                        header=header.push(pill("Apply to timeline",apply.clone(),2).width(Fill)
                            .on_press_maybe((!e.busy && !e.export.busy && !e.closing).then_some(apply)));
                    }
                    if t.left!=t.right
                        && let Some(left)=pieces.iter().find(|p|p.id==t.left)
                        && let Some(right)=pieces.iter().find(|p|p.id==t.right)
                        && right.start>left.start+left.len {
                        let ms=(right.start-left.start-left.len) as f64/48.;
                        controls=controls.push(hint(format!("{ms:.0} ms gap · Clips and sound stay in place.")));
                    }
                    let description=match t.style {
                        JCut=>"Incoming sound leads its picture. Audio stays at the cut.",
                        LCut=>"Outgoing sound continues under the next picture.",
                        MatchCut=>"Align similar poses at the midpoint for a direct cut.",
                        SmashCut=>"Cut abruptly at the edit. No blend or audio change.",
                        Fade=>"Fade video and graphics through black. Sound stays in place.",
                        FadeIn=>"Fade video and graphics in from black. Sound stays in place.",
                        FadeOut=>"Fade video and graphics out to black. Sound stays in place.",
                        _ if t.fit=>"Hold the edge frames where footage runs out. Clip speed and audio stay in sync.",
                        _=>"Blend the extra footage around the cut. Audio stays in place.",
                    };
                    controls=controls.push(hint(if choice.is_none() {
                        if t.fit {"Click to preview. Blends hold the edge frames when needed."}
                        else {"Click a card to preview this range."}
                    } else {description}));
                    if !matches!(t.style,Fade|FadeIn|FadeOut) && [t.left,t.right].iter().all(|&id|row(id).is_some_and(|r|r.0==1))
                        && pieces.iter().any(|p|p.lanes==4 && p.start<t.end && p.start+p.len>t.start) {
                        controls=controls.push(hint("A graphics layer covers this video. Scene fades include graphics."));
                    }
                    if t.fit && matches!(t.style,JCut|LCut|MatchCut) {
                        controls=controls.push(hint("Short handles · hold edge frames"));
                    }
                    let overlaps=e.session.transitions.iter().filter(|old|old.start<t.end&&old.end>t.start).count();
                    if overlaps>0 && current.is_none() {
                        controls=controls.push(hint(format!("Apply replaces {overlaps} overlapping transition(s).")));
                    }
                    if let Some((a,b))=shorter {
                        controls=controls.push(pill("Shorten to handles",select(&t,a,b),1).width(Fill));
                    }
                    if preview || current.is_some() {
                        controls=controls.push(row![
                            pill("Replay",M::ReviewTransition(t,e.media_revision),1).width(Fill),
                            pill("Original",M::ReviewTransition(Transition{bypass:true,..t},e.media_revision),1).width(Fill)
                        ].spacing(5));
                    }
                }
            }
            if let Some(old)=current.filter(|old|choice==Some(old.style)) {
                controls=controls.push(row![
                    pill(if old.bypass {"Enable"}else{"Bypass"},
                        M::SaveTransition(Transition{bypass:!old.bypass,..*old},e.media_revision,false),1).width(Fill),
                    pill("Remove",M::SaveTransition(*old,e.media_revision,true),1).width(Fill)
                ].spacing(5));
            }
            let mut tiles=w::Column::new().spacing(7).width(Fill);
            // Three equal columns. Reserve two lines for the longer labels
            // and keep the last, incomplete row aligned with the rows above.
            let art_height=((width-24.-8.-12.-24.)/3.*0.66).max(1.);
            for chunk in gallery.chunks(3) {
                let mut line=w::Row::new().width(Fill).spacing(6);
                for (kind,label,art) in chunk {
                    let selected=choice==Some(*kind) || matches!((*kind,choice),(Fade,Some(FadeIn|FadeOut))|(JCut,Some(LCut)));
                    line=line.push(button(column![
                        w::svg(art.clone()).width(Fill).height(art_height).content_fit(iced::ContentFit::Contain),
                        text(*label)
                            .size(if matches!(kind,Fade|JCut) {10.} else {11.}).width(Fill).height(28.).align_x(Center).align_y(Center)
                    ].spacing(3).align_x(Center)).width(Fill).padding(4)
                        .style(move |theme,status| {
                            let tile=style(theme,if selected{2}else{1},status);
                            button::Style {border:tile.border.rounded(8),..tile}
                        })
                        .on_press(M::ChooseTransition(*kind)));
                }
                for _ in chunk.len()..3 { line=line.push(horizontal_space()); }
                tiles=tiles.push(line);
            }
            if !e.session.transitions.is_empty() {
                tiles=tiles.push(title("On the timeline"));
                for t in &e.session.transitions {
                    tiles=tiles.push(button(text(format!("{}  ·  {}{}",time(t.start),name(t.style),
                        if t.bypass {"  ·  Off"}else{""})).size(12)).width(Fill)
                        .on_press(select(t,t.start,t.end)).style(|t,s|style(t,1,s)));
                }
            }
            let cards=scroll_area(column![controls,tiles].spacing(9)
                .padding(iced::Padding::new(0.).right(8))).id(scrollable::Id::new("edit-inspector")).height(Fill);
            return container(column![header,cards].spacing(9))
                .padding(12).width(width).height(Fill).style(panel).into();
        }
        P::Action("Precision edits", "CC-83") => {
            use creator_contracts::domain::TrimKind::*;
            list = list.push(title("Precision edits"))
                .push(pill("Cut before playhead",M::CutSide(true),1).width(Fill))
                .push(pill("Cut after playhead",M::CutSide(false),1).width(Fill));
            if let Some(p) = picked {
                let paired = p.paired_audio.or_else(|| pieces.iter().find(|q| q.paired_audio == Some(p.id)).map(|q| q.id));
                let layer = |p: &creator_contracts::domain::Splice| {
                    let row = p.track.filter(|n| *n > 0).map_or(match p.lanes { 4 => 0,2 => 2,_ => 1 }, |n| 2 + u64::from(n));
                    e.session.rows.iter().find(|r| r.0 == row).map_or("Timeline",|r| r.1.as_str())
                };
                let mut tracks = if raw.is_some() {
                    if p.lanes & 1 != 0 { "Video" } else { "Audio" }
                } else { layer(p) }.to_string();
                if let Some(sound) = pieces.iter().find(|q| Some(q.id) == paired) {
                    tracks.push_str(&format!(" + {}",layer(sound)));
                } else if p.lanes == 3 { tracks.push_str(" + Audio"); }
                list = list.push(hint(format!("Clip #{} · {tracks}", p.id)))
                    .push(hint("Signed frames · − earlier, + later"))
                    .push(text_input("1",v.range_fields[2].as_deref().unwrap_or("1"))
                        .on_input(|s| M::RangeField(2,s)).size(13).padding(6));
                for (label, op) in [("Trim start",Head),("Trim end",Tail),("Roll end",Roll),
                    ("Slip source",Slip),("Slide clip",Slide),("Join next",Join),("Duplicate",Duplicate),
                    (if paired.is_some() || p.lanes == 3 { "Unlink audio" } else { "Link audio" },Link)] {
                    list = list.push(pill(label,M::Precision(op,None),1).width(Fill));
                }
                list = list.push(hint("Unlink to trim picture and sound independently for J and L cuts."))
                    .push(pill("Three-point overwrite",open("Overwrite","CC-83"),1).width(Fill));
            } else { list = list.push(hint("Select a clip on the timeline for precision trims.")); }
        }
        P::Action("Overwrite", _) => {
            if let Some(p) = picked {
                let names = pieces.iter().filter(|q| q.id == p.id || q.paired_audio == Some(p.id) || Some(q.id) == p.paired_audio)
                    .flat_map(|q| [1,2].into_iter().filter(move |mask| q.lanes & mask != 0)
                        .map(move |mask| q.track.map_or(if mask == 1 {1} else {2},|n| u64::from(n)+2)))
                    .filter_map(|id| e.session.rows.iter().find(|r| r.0 == id).map(|r| r.1.as_str())).collect::<Vec<_>>();
                list = list.push(title("Overwrite")).push(hint(format!("Replace on {} · ms", names.join(" + "))));
                for (i,name) in [(2,"Source in"),(3,"Timeline in"),(4,"Timeline out")] {
                    list = list.push(hint(name)).push(text_input(name,v.range_fields[i].as_deref().unwrap_or(""))
                        .on_input(move |s| M::RangeField(i,s)).size(13).padding(6));
                }
                let number = |i:usize| v.range_fields[i].as_ref()?.parse::<i64>().ok();
                if let (Some(src),Some(a),Some(b)) = (number(2),number(3),number(4))
                    && src >= 0 && b > a && a >= 0 {
                    let out = i128::from(src) + i128::from(b-a)*i128::from(p.source_len.unwrap_or(p.len))/i128::from(p.len);
                    list = list.push(hint(format!("Source out · {out} ms")))
                        .push(pill("Overwrite",M::Precision(creator_contracts::domain::TrimKind::Overwrite {from:0,to:0},None),2).width(Fill));
                }
            }
        }
        P::Action(_, "CC-112") => {
            use creator_ui::cc_057::LABELS;
            list=list.push(title("Captions"));
            let tracks:std::collections::BTreeSet<_>=e.session.splices.iter().flat_map(|v|v.iter())
                .filter(|p|p.lanes&2!=0).map(|p|p.track.unwrap_or_default()).collect();
            let name=|n:u32|e.session.rows.iter().find(|r|r.0==2+u64::from(n)).map_or("Audio",|r|r.1.as_str());
            let chosen=e.caption_track.filter(|n|tracks.contains(n))
                .or_else(||tracks.iter().copied().find(|&n|name(n)=="Narration")).or_else(||tracks.first().copied());
            let online=e.scene.cloud && e.scene.saved_account.is_some() && !e.scene.model.trim().is_empty();
            if !e.caption_note.is_empty(){list=list.push(hint(e.caption_note.clone()));}
            if e.caption_owner.is_some(){
                list=list.push(pill("Stop",M::CaptionStop,1).width(Fill));
            }else{
                if !online {
                    list=list.push(hint("Enable OpenAI, save your API key and select a model to transcribe or translate."))
                        .push(pill("AI settings",M::Scene(crate::SceneAction::OpenSettings),1).width(Fill));
                }
                if let Some(track)=chosen {
                    let option=|n:u32|format!("{} · {}",n+1,name(n));
                    list=list.push(hint("Narration track")).push(pick_list(
                        tracks.into_iter().map(option).collect::<Vec<_>>(),Some(option(track)),|v:String|
                        M::CaptionTrack(v.split_whitespace().next().and_then(|n|n.parse::<u32>().ok()).unwrap_or(1).saturating_sub(1))
                    ).text_size(13).width(Fill));
                    if online {list=list.push(pill("Transcribe",M::CaptionRequest(track,false),2).width(Fill));}
                }else{list=list.push(hint("Add narration to the timeline first."));}
                if e.caption_draft.as_ref().is_some_and(|d|d.2!=e.media_revision) {
                    list=list.push(hint("Timeline changed. Transcribe the current revision again."))
                        .push(pill("Discard draft",M::CaptionReset,1).width(Fill));
                }else{
                    let lines=e.caption_draft.as_ref().map_or(&e.session.band,|v|&v.0);
                    if !lines.is_empty(){
                        let page=e.caption_page.min((lines.len()-1)/5);
                        for (i,(a,b,line)) in lines.iter().enumerate().skip(page*5).take(5){
                            list=list.push(hint(format!("{} – {}",time(*a),time(*b))))
                                .push(text_input("Caption",line).on_input(move|v|M::CaptionEdit(i,v)).size(14).padding(7));
                        }
                        if lines.len()>5 {
                            list=list.push(row![pill("Previous",M::CaptionPage(page.saturating_sub(1)),1).width(Fill),
                                hint(format!("{}/{}",page+1,lines.len().div_ceil(5))),
                                pill("Next",M::CaptionPage(page+1),1).width(Fill)].spacing(6).align_y(Center));
                        }
                        if e.caption_draft.is_some(){
                            list=list.push(pill("Apply captions",M::CaptionApply(false),2).width(Fill))
                                .push(pill("Discard draft",M::CaptionReset,1).width(Fill));
                        }
                        if online {
                            list=list.push(hint("Caption language"))
                                .push(w::pick_list(LABELS,LABELS.get(e.caption_target).copied(),|label|
                                    M::CaptionTarget(LABELS.iter().position(|&v|v==label).unwrap_or(0)))
                                    .text_shaping(Shaping::Advanced).text_size(12).width(Fill))
                                .push(pill("Translate captions",M::CaptionRequest(chosen.unwrap_or_default(),true),1).width(Fill));
                        }
                    }
                }
                if !e.session.band_locale.is_empty(){
                    list=list.push(pill("Remove captions",M::CaptionApply(true),1).width(Fill));
                }
            }
            if !e.session.transcript.is_empty() {
                list = list.push(pill("Select spoken words",open("Transcript","CC-81"),1).width(Fill));
            }
        }
        P::Action(ACOUSTIC_TRACING,"CC-118") => {
            use std::sync::atomic::Ordering;
            let tracks:std::collections::BTreeSet<_>=e.session.splices.as_deref().map(Vec::as_slice).unwrap_or(pieces)
                .iter().filter(|p|p.lanes&2!=0).map(|p|p.track.unwrap_or_default()).collect();
            let track=e.acoustic.as_ref().map_or(e.audio_target,|a|a.track);
            let whole=e.acoustic.as_ref().map_or(v.range.is_none(),|a|a.whole);
            let mut body=w::Column::new().spacing(6);
            let mut footer=w::Column::new().spacing(5);
            let cleaned=pieces.iter().any(|p|p.lanes&2!=0 && p.track.unwrap_or_default()==track
                && e.session.trade_show.contains_key(&p.source));
            if tracks.is_empty() {
                body=body.push(hint("Add an audio clip or a video with sound to the timeline."));
            } else {
                let options:Vec<_>=tracks.iter().map(|n| {
                    let name=e.session.rows.iter().find(|r|r.0==2+u64::from(*n)).map_or("Audio",|r|r.1.as_str());
                    format!("{} · {name}",n+1)
                }).collect();
                let current=options.iter().zip(&tracks).find(|(_,n)|**n==track).map(|(s,_)|s.clone());
                let choose=pick_list(options,current,move |name:String|M::ListenScope{
                    track:name.split_whitespace().next().and_then(|x|x.parse::<u32>().ok()).unwrap_or(1).saturating_sub(1),
                    whole,play:false,proxy:None}).placeholder(translate("Choose track")).width(Fill).text_size(12).padding(6);
                let range=pill("Highlight",M::ListenScope{track,whole:false,play:false,proxy:None},if !whole{2}else{1}).width(Fill);
                let range=if v.range.is_none(){button(text("Highlight").size(12)).width(Fill).height(33).style(|t,s|style(t,1,s))}else{range};
                if let Some(a)=e.acoustic.as_ref().filter(|a|a.proxy.is_some()) {
                    body=body.push(row![text("Full clip preview").size(14),horizontal_space(),
                        hint(format!("{} – {}",time(a.start),time(a.end)))].height(33).align_y(Center));
                } else {
                    body=body.push(row![choose,pill("Whole track",M::ListenScope{track,whole:true,play:false,proxy:None},if whole{2}else{1}).width(Fill),range].spacing(5));
                }
                if let Some(a)=&e.acoustic {
                    let ready=a.monitor.ready.load(Ordering::Acquire);
                    let playing=a.monitor.playing.load(Ordering::Relaxed);
                    let stale=!whole && v.range.map(|(l,r,_)|(l,r))!=Some((a.start,a.end));
                    let sources=4+a.monitor.voices.load(Ordering::Acquire);
                    let scanning=a.monitor.finish_mix.load(Ordering::Acquire);
                    let detected=a.monitor.detected.load(Ordering::Acquire);
                    let rows=(0..sources).chain((8..11).filter(|i|detected&(1<<i)!=0));
                    let count=rows.clone().filter(|&i|!a.muted[i] && a.gains[i]>0).count();
                    let status=if a.scrub.is_some() {"Seeking…".into()} else if a.monitor.buffering.load(Ordering::Acquire) {"Buffering…".into()} else if scanning {
                        format!("Analyzing · {}%",a.monitor.analyzed.load(Ordering::Acquire)*100/(a.end-a.start) as u64)
                    } else if a.spike.is_some() && a.proxy.is_none() {"Event preview".into()} else if stale {"Refresh highlight".into()}else if a.error.is_some(){"Unavailable".into()}
                        else if a.tracking && a.monitor.turns.get().is_none() && a.spike.is_none() {
                            format!("Matching voices · {}%",a.monitor.profile_progress.load(Ordering::Acquire))
                        } else if !ready {"Preparing audio…".into()}else if a.compare{"Original".into()}
                        else if count==0 {"None · silent".into()}else if count==1 {"1 source selected".into()}
                        else{format!("{count} sources selected")};
                    let voices=pill(if a.tracking {"Forget voices"} else {"Track voices"},M::ListenVoices,if a.tracking{2}else{1}).width(119).height(28);
                    if let Some(event)=&a.spike {
                        body=body.push(row![hint(format!("{} · {} · {} ms",if event.slot==8{"Transient"}else{"Impact"},time(event.at),
                                event.blocks.last().map_or(0,|v|(v.1-event.at)/48))),
                            horizontal_space(),pill(if a.proxy.is_some(){"Discard"}else{"Back to mix"},M::ListenSpike(None),1).height(28).width(108)].align_y(Center));
                    } else if let Some((_,mask))=a.proxy {
                        let name=a.clips.first().map_or("Audio",|p|p.1.as_str());
                        let removed=rows.clone().filter(|i|mask&(1<<i)!=0).count();
                        let mut toolbar=row![hint(format!("{} · {removed} removed",short(name,20))),horizontal_space()].spacing(5);
                        if !a.tracking && mask&1==0 {toolbar=toolbar.push(voices);}
                        body=body.push(toolbar.push(pill("Discard",M::ListenScope{track,whole:true,play:false,proxy:None},1)
                                .height(28).width(80)).align_y(Center));
                    } else {
                    body=body.push(row![
                        tooltip(voices,text(if a.tracking {"Clear local profiles. A custom voice mix mutes speech."}
                            else {"Match speech across pauses. Profiles stay in memory."}).size(12),tooltip::Position::Bottom).style(quiet),
                        hint(format!("{} – {}",time(a.start),time(a.end))),horizontal_space(),
                        pill(if a.levels_open{"Chart"}else{"Levels"},M::ListenLevels,if a.levels_open{2}else{1}).height(28).width(75)
                    ].align_y(Center).spacing(8));
                    }
                    let lane_height=if a.tracking {48}else{33};
                    let chart_h=(height-302.).max((67+rows.clone().count()*lane_height).max(211) as f32);
                    let mut brand=row![].align_y(Center).spacing(10);
                    if width>=485. {
                        brand=brand.push(text("N E X Y R A").size(13).color(Color::WHITE))
                            .push(text("|").size(16).color(SUB));
                    }
                    brand=brand.push(text(ACOUSTIC_TRACING).size(15).color(Color::WHITE))
                        .push(text(status).size(12).color(iced::color!(0x76f6ca)));
                    let plot=w::Canvas::new(acoustic::Plot::Chart(a)).width(Fill).height(chart_h);
                    let legend=if a.spike.is_some() {"Highlighted event only"}else if a.proxy.is_some() && a.tracking {"Click a speaker to keep only their voice."}
                        else if a.proxy.is_some() {"Use the dots to remove or restore signals."}else if stale {"Click Highlight to load your new selection."}
                        else if cfg!(target_os="macos") {"Click a spike to hear it · Cmd-click to combine"}
                        else {"Click a spike to hear it · Ctrl-click to combine"};
                    if a.levels_open {
                        body=body.push(brand);
                        if a.tracking && let Some(stats)=a.monitor.voice_stats.get() {
                            let lead=a.monitor.dominant.load(Ordering::Acquire);
                            if lead!=0 {
                                body=body.push(hint("Detected before filtering · Similarity compares each voice with the dominant one."));
                                for (id,&(times,ticks,score)) in stats.iter().enumerate().take(sources-4) {
                                    let role=if lead==id+4 {"Dominant".to_owned()}else{format!("Similarity {score:.2}")};
                                    let unit=if times==1 {"appearance"}else{"appearances"};
                                    body=body.push(text(format!("{} · {times} {unit} · {:.2} s · {role}",acoustic::NAMES[id+4],ticks as f64/48000.)).size(12).color(acoustic::COLORS[id+4]));
                                }
                            } else {body=body.push(hint("No consistent voice match. Speech stays in Unresolved."));}
                        }
                    } else {
                    let zoom=if a.zoom>1. || a.zoom_target>1. {
                        button(text(format!("{:.2}× · Fit",a.zoom)).size(11))
                            .on_press(M::ListenZoom(0.,Point::ORIGIN)).style(|t,s|style(t,1,s))
                    } else {
                        button(text("Scroll to zoom").size(11).color(SUB)).style(|t,s|style(t,0,s))
                    };
                    body=body.push(container(column![
                        brand,plot,row![text(legend).size(12).color(iced::color!(0xe6ebf1)),
                            horizontal_space(),zoom.padding([2,6])].align_y(Center)
                    ].spacing(3)).padding(10).width(Fill).style(|_|container::Style{
                        background: Some(iced::color!(0x111315).into()),
                        border:iced::Border{color:iced::color!(0x324352),width:1.,radius:10.into()},..Default::default()
                    }));
                    }
                    let button_text=if a.done || a.monitor.ended.load(Ordering::Acquire){"Replay"}else if playing{"Pause"}else{"Listen"};
                    let mut apply=button(container(text(if a.proxy.is_some(){"Add to timeline"}else if whole{"Apply to track"}else{"Apply to range"}).size(12))
                        .center_x(Fill).center_y(Fill)).height(33).width(Fill).style(|t,s|style(t,2,s));
                    let editable=ready && !scanning && !stale && !a.compare && !e.busy && !e.export.busy && a.error.is_none();
                    if editable && a.marked.is_none() && (a.proxy.is_none_or(|(_,mask)|mask!=0) || !a.snips.is_empty()) {
                        apply=apply.on_press(M::ListenApply);
                    }
                    if a.spike.is_none() && !a.levels_open {
                        let mut tools=row![].spacing(5).align_y(Center);
                        if let Some((slot,l,r))=a.marked {
                            let name=if slot==0 && a.tracking {"Unresolved"}else{acoustic::NAMES[slot]};
                            let mut snip=button(text("Snip").size(12)).style(|t,s|style(t,2,s)).padding([5,14]);
                            if editable { snip=snip.on_press(M::ListenSnip); }
                            tools=tools.push(text(format!("{name} · {} – {}",time(l),time(r))).size(12).width(Fill).color(iced::color!(0xffdf3d)))
                                .push(pill("Clear",M::ListenMark(None),1).width(62).height(28))
                                .push(tooltip(snip,text("Silence this part of the trace in the preview"),w::tooltip::Position::Top));
                        } else {
                            tools=tools.push(text(if a.zoom>1. {"Drag to pan · Shift-drag a trace to snip"}else{"Drag the white line to seek · Space to play/pause · Shift-drag to snip"}).size(12).width(Fill));
                            if !a.snips.is_empty() && editable {
                                tools=tools.push(pill("Undo snip",M::ListenUndoSnip,1).width(94).height(28));
                            }
                        }
                        footer=footer.push(tools.height(30));
                    }
                    if let Some(err)=&a.error {footer=footer.push(hint(err.clone()));}
                    else if scanning {footer=footer.push(hint("Finishing audio analysis before Apply. Close to cancel."));}
                    else if a.monitor.underruns.load(Ordering::Relaxed)>0 {footer=footer.push(hint("Output buffer ran low. Replay to check this section."));}
                    else if !a.snips.is_empty() {footer=footer.push(hint(format!("{} {} staged · {}.",a.snips.len(),if a.snips.len()==1 {"snip"}else{"snips"},if a.compare {"Listening without snips"} else {"Commit the preview to keep these edits"})));}
                    else if a.proxy.is_some_and(|(_,mask)|mask==0) {footer=footer.push(hint("All signals restored. No changes to add."));}
                    else if a.spike.is_some() && a.proxy.is_none() {footer=footer.push(hint("Listen for speech before removing this burst."));}
                    else if a.spike.is_some() {footer=footer.push(hint("One event removed · Compare with Before or discard to restore."));}
                    else if a.proxy.is_some() && !a.tracking && !a.muted[0] {footer=footer.push(hint("Speech includes everyone. Use Track voices to isolate one person."));}
                    else if a.proxy.is_some() {footer=footer.push(hint("Preview only · Other saved levels are preserved."));}
                    else if a.mixed_regions {footer=footer.push(hint("Listening to the saved mix. All resets it to the original."));}
                    else if cleaned {footer=footer.push(hint("Original includes the saved voice processing and clip volume."));}
                    else if a.tracking && a.monitor.turns.get().is_some() && sources==4 {footer=footer.push(hint("No consistent voice match. Speech stays in Unresolved."));}
                    else if a.tracking {footer=footer.push(hint("Click a voice to isolate it. Levels shows appearances, duration and similarity."));}
                    else {footer=footer.push(hint("Speech includes everyone. Use Track voices to isolate one person."));}
                    let grip=w::Canvas::new(acoustic::Plot::Grip(Size::new(width,height))).width(26).height(33);
                    let controls=row![grip,pill(button_text,M::ListenToggle,1).width(Fill),
                        pill(if a.compare{"Hear mix"}else if a.proxy.is_some(){"Before"}else{"Original"},M::ListenCompare,if a.compare{2}else{1}).width(Fill)];
                    let controls=if a.proxy.is_some(){controls}else{controls.push(pill("All",M::ListenReset,1).width(58))};
                    if let Some(event)=&a.spike && a.proxy.is_none() {
                        footer=footer.push(row![pill("Hear event",M::ListenSpike(Some(event.at)),1).width(Fill),
                            pill("Delete event",M::SignalMenu(event.slot),2).width(Fill)].spacing(6));
                    }else{
                        footer=footer.push(controls.push(apply).spacing(6));
                    }
                    if a.levels_open {
                    for (i,(name,default)) in [("Voice isolation",75u8),("Transient sensitivity",65),("Speech protection",90)].into_iter().enumerate() {
                        body=body.push(row![text(name).size(12).width(134),
                            w::slider(0u8..=100,a.tuning[i],move|g|M::ListenTuning(i,g)).width(Fill),
                            text(format!("{}%",a.tuning[i])).size(12).width(41),
                            pill("Reset",M::ListenTuning(i,default),1).height(28).width(65)].align_y(Center).spacing(7));
                    }
                    if a.tracking {
                        let strength=match a.tuning[0] {
                            0=>"Off", 1..=25=>"Gentle", 26..=50=>"Balanced", 51..=75=>"Aggressive",
                            _=>"Maximum · May distort speech",
                        };
                        body=body.push(hint(format!("Voice isolation · {strength}")));
                        if detected & (1<<10)!=0 {
                            body=body.push(hint("Click Residual noise to hear the estimate. Choose All, then mute it to hear the cleanup."));
                        } else if a.monitor.masks.get().is_some() {
                            body=body.push(hint("No separate residual noise detected in this selection."));
                        }
                    } else {
                        body=body.push(hint("Use Track voices to estimate residual noise and adjust voice isolation."));
                    }
                    body=body.push(hint("Raise sensitivity to catch more bursts. Raise protection to keep consonants."));
                    for i in rows {
                        let active=!a.muted[i]&&a.gains[i]!=0;
                        body=body.push(row![
                            button(text(if a.tracking && i==0 {"Unresolved"}else{acoustic::NAMES[i]}).color(acoustic::COLORS[if i==0 && !a.tracking {4}else{i}]).size(12)).width(110).padding(4)
                                .on_press(M::ListenSolo(i,false)).style(|t,s|style(t,0,s)),
                            w::slider(0u8..=200,a.gains[i],move |g|M::ListenGain(i,g)).width(Fill),
                            text(format!("{}%",a.gains[i])).width(41).size(11).align_x(iced::alignment::Horizontal::Right),
                            pill(if active{"Mute"}else{"Add"},M::ListenSolo(i,true),1).height(28).width(65)
                        ].align_y(Center).spacing(7));
                    }
                    if a.tracking {
                        let cutoff=a.monitor.cutoff.load(Ordering::Acquire);
                        body=body.push(row![
                            text("Match cutoff").size(12).width(100),
                            w::slider(45u8..=85,cutoff,M::ListenCutoff).width(Fill),
                            text(format!("{:.2}",f32::from(cutoff)/100.)).size(12).width(41),
                            pill("Reset",M::ListenCutoff(45),1).height(28).width(65)
                        ].align_y(Center).spacing(7));
                    }
                    body=body.push(hint(if a.tracking {
                            "Solo a speaker and raise the cutoff to reject weaker matches. Speech below that cosine similarity moves to Unresolved."
                        } else {"Speech includes all voices. Background, low noise and hiss are estimates of the remaining sound."}));
                    }
                } else {
                    body=body.push(hint(if e.info.starts_with("Select a range containing sound") {
                        e.info.clone()
                    } else {
                        "Choose a track and a scope to analyze. Highlight a section with the timeline range tool.".into()
                    }));
                }
            }
            return container(column![top,scroll_area(body.padding(iced::Padding::new(0.).right(9))).id(scrollable::Id::new("edit-inspector")).height(Fill),footer]
                .spacing(7)).padding(12).width(width).height(Fill).style(panel).into();
        }
        P::Action(_, "CC-147") => {
            use crate::{SceneAction as A, SceneJob as J};
            let s = &e.scene;
            let busy=s.owner.is_some() || matches!(e.file_operation,Some("scene-revision"|"scene-clip"));
            // CC-157. Use the saved connection reference, never inspect a secret
            // or contact the provider in response to pointer movement.
            let chat_status = match (s.cloud, s.saved_account.is_some()) {
                (false, false) => Some("ChatGPT is off. No API key is saved."),
                (false, true) => Some("ChatGPT is off."),
                (true, false) => Some("ChatGPT needs an OpenAI API key."),
                (true, true) => None,
            };
            // The assistant has a single dark surface, including its editors.
            // Alternate palettes continue to own contrast and focus indicators.
            let compact = height < 610. || width < 960.;
            let inset = if compact { 12. } else { 18. };
            let side = (width * 0.315).clamp(284., 498.);
            let stage_width = (width - side - 3. * inset).max(1.);
            let edit_style = |t: &Theme, status: w::text_editor::Status| {
                let mut field = w::text_editor::default(t, status);
                if !mono(t) && t.palette().primary != RED {
                    field.background = iced::color!(0x061724).into();
                    field.value = INK;
                    field.placeholder = SUB;
                    field.selection = iced::color!(0x275b90);
                    field.border = Border::default().rounded(12).width(1.).color(match status {
                        w::text_editor::Status::Focused => CYAN,
                        w::text_editor::Status::Hovered => iced::color!(0x417495),
                        _ => LINE,
                    });
                }
                field
            };
            let input_style = |t: &Theme, status: w::text_input::Status| {
                let mut field = w::text_input::default(t, status);
                if !mono(t) && t.palette().primary != RED {
                    field.background = iced::color!(0x061724).into();
                    field.value = INK;
                    field.placeholder = SUB;
                    field.border = Border::default().rounded(10).width(1.).color(
                        if matches!(status, w::text_input::Status::Focused) { CYAN } else { LINE });
                }
                field
            };
            let select_style = |t: &Theme, status: w::pick_list::Status| {
                let mut field = w::pick_list::default(t, status);
                if !mono(t) && t.palette().primary != RED {
                    field.background = PALE.into();
                    field.text_color = INK;
                    field.placeholder_color = SUB;
                    field.handle_color = INK;
                    field.border = Border::default().rounded(10).width(1.).color(
                        if matches!(status, w::pick_list::Status::Active) { LINE } else { CYAN });
                }
                field
            };
            let control = |name, action: A, mode| {
                pill(name, M::Scene(action.clone()), mode)
                    .on_press_maybe((!busy).then_some(M::Scene(action)))
                    .width(Fill)
                    .style(move |theme, status| {
                        if matches!(status, button::Status::Disabled) && !mono(theme) && theme.palette().primary != RED {
                            let mut base = style(theme, 1, status);
                            base.text_color = SUB;
                            return base;
                        }
                        style(theme, mode, status)
                    })
            };
            // CC-147. Manual and Advanced share the working tree and the
            // same inspection guard. Own only the path that is actually picked.
            let file_selector = || {
                let mut paths = s.files.keys().map(String::as_str).collect::<Vec<_>>();
                if !s.files.contains_key(&s.file) {
                    paths.push(&s.file);
                }
                w::pick_list(paths, Some(s.file.as_str()), |name: &str| {
                    M::Scene(A::Switch(name.to_owned()))
                }).text_shaping(Shaping::Advanced).style(select_style).text_size(13).width(Fill)
            };
            let scale=s.scale.unwrap_or(100);
            let anchor=s.movie.as_ref().and_then(|m|m.range).map_or(s.anchor,|r|r.0);
            let duration=s.movie.as_ref().map_or(1,|m|{
                let b=&m.binding;
                (b.frames*48000*u64::from(b.fps_denominator)).div_ceil(u64::from(b.fps)) as i64
            });
            let video=s.target.is_some();
            let origin=if video {anchor} else {0};
            let elapsed=(v.position-origin).clamp(0,duration);
            let current_frame = s.movie.as_ref().map_or(0, |movie| {
                let b = &movie.binding;
                (elapsed as u64 * u64::from(b.fps) / (48000 * u64::from(b.fps_denominator))).min(b.frames - 1)
            });
            let preview=s.movie.as_ref().filter(|_|s.deploy.is_none()).map(|movie|{
                if !video && let Some(frame) = &v.picture {
                    return frame.clone();
                }
                movie.preview[(current_frame / movie.step) as usize].clone()
            });
            let mut footer = column![].spacing(6);
            if !s.note.is_empty() && (preview.is_some() || s.live.is_some()) {
                footer = footer.push(scroll_area(hint(s.note.clone())).height(iced::Length::Fixed(38.)));
            }
            if s.owner.is_some() {
                footer = footer.push(pill("Stop", M::Scene(A::Stop), 2).width(Fill));
            }
            let updating=s.chat_source.is_some();
            list=column![].spacing(10).width(Fill);
            if !s.library_status.is_empty() && (s.manual || s.expanded || s.shelf) {
                list=list.push(hint(s.library_status.clone()));
            }
            let has_source = (s.shelf || !s.expanded || s.manual && preview.is_none() && !busy)
                && s.editor.lines().any(|line| !line.trim().is_empty());
            let prompt = || w::text_editor(&s.prompt).padding(12).style(edit_style)
                .height(if compact {102.} else {136.}).size(14)
                .placeholder(translate(if updating {"Make the arrows blue and slow down the last step…"}
                    else {"Describe your animation, for example a three-step approval process…"}))
                .on_action(|a|M::Scene(A::Prompt(a)));
            if s.shelf {
                let ready=!busy && s.library_job.is_none() && s.candidate.is_none();
                if s.candidate.is_some() {
                    list=list.push(hint("Accept or discard the pending ChatGPT draft before opening a script."));
                } else if has_source {
                    list=list.push(title("Save current script"))
                        .push(hint("Title"))
                        .push(text_input("Name your animation",&s.script_title).style(input_style).padding(9).on_input(|v|M::Scene(A::LibraryTitle(v))))
                        .push(hint("Use case"))
                        .push(text_input("Describe a use case",&s.use_case).style(input_style).padding(9).on_input(|v|M::Scene(A::UseCase(v))))
                        .push(control("Save to library",A::LibrarySave(false),2)
                            .on_press_maybe(ready.then_some(M::Scene(A::LibrarySave(false)))))
                        .push(w::horizontal_rule(1));
                }
                list=list.push(row![title("Saved scripts"),horizontal_space(),hint("On this device")].align_y(Center));
                if s.library.is_empty() && s.library_job.is_none() {
                    list=list.push(hint("Paste Python in Manual or Advanced to save it here automatically."));
                }
                for (id,name,description) in &s.library {
                    let mut item=column![w::text(name.clone()).shaping(Shaping::Advanced).size(16)].spacing(4).width(Fill);
                    if !description.is_empty(){item=item.push(hint(description.clone()));}
                    let open=A::LibraryOpen(*id);
                    list=list.push(container(row![item,pill("Open",M::Scene(open.clone()),1)
                        .on_press_maybe(ready.then_some(M::Scene(open)))]
                        .align_y(Center).spacing(10)).padding(12).width(Fill).style(quiet));
                }
            } else if !s.expanded {
                let existing = !updating && (s.candidate.is_some() || has_source);
                let question = if updating {"What would you like to change?"} else {"What would you like to show?"};
                let mut composer = column![title(question), prompt()].spacing(10).width(Fill);
                if existing {
                    composer=composer.push(control("Use current animation",A::UseAnimation,1));
                } else if s.cloud {
                    composer=composer.push(control(if updating {"Update & preview"}else{"Create & preview"}, A::Start(J::Write),2)
                        .on_press_maybe((!busy && s.prompt.lines().any(|line|!line.trim().is_empty())).then_some(M::Scene(A::Start(J::Write)))))
                        .push(hint(if updating {
                            "Sends your changes and this animation’s source to OpenAI, including any error details. API charges apply."
                        } else {
                            "Only your description goes to OpenAI. API charges apply separately from ChatGPT."
                        }));
                } else {
                    composer=composer.push(checkbox("Use OpenAI for this session",false).on_toggle(|v|M::Scene(A::Cloud(v))));
                }
                // Pin the prompt while reviewing earlier turns. Short windows
                // keep one scroll region so the render controls stay reachable.
                if !s.conversation.is_empty() && height >= 700. && side >= 350. {
                    footer = column![composer, footer].spacing(8);
                } else {
                    list = list.push(composer);
                }
                if updating && s.cloud && !busy {
                    list=list.push(hint("Source included with your changes"))
                        .push(scroll_area(w::text(s.candidate.clone().unwrap_or_else(||s.editor.text())).shaping(Shaping::Advanced)
                            .font(iced::Font::MONOSPACE).size(12)).height(108));
                    if let Some(issue)=&s.diagnostic {
                        list=list.push(hint(issue.clone()));
                    }
                }
                if (existing || updating) && s.candidate.is_none() {
                    list=list.push(control("New animation",A::NewAnimation,1));
                }
                if s.candidate.is_none() && s.entry.is_some() && s.movie.is_none() && s.diagnostic.is_none() {
                    list=list.push(control("Preview current animation",A::SavePreview,1));
                }
                list=list.push(row![control("AI settings", A::OpenSettings, 1),
                    control("Advanced",A::Expand,1)].spacing(8));
                if !s.conversation.is_empty() {
                    for (request, response) in s.conversation.iter().rev() {
                        list = list.push(container(text(request).size(14)).padding(12).width(Fill)
                            .style(|t|surface(t, PALE, LINE, 13., 1., true)));
                        if !response.is_empty() {
                            list = list.push(text("ChatGPT").size(13).style(|t| w::text::Style { color: Some(tone(t, CYAN)) }))
                                .push(text(response).size(14));
                        }
                    }
                }
            } else if s.manual && !s.manual_tools && s.candidate.is_none() {
                let engine = if s.community {"Manim Community"} else {"ManimGL"};
                list = list.push(row![
                        control("Waves demo", A::HarmonicDemo, 1).width(104)
                            .on_press_maybe((!busy && s.candidate.is_none()).then_some(M::Scene(A::HarmonicDemo))),
                        horizontal_space(),
                        w::pick_list(["ManimGL", "Manim Community"], Some(engine),
                            |name| M::Scene(A::Community(name=="Manim Community"))).style(select_style).text_size(13)
                            .width((side - 2. * inset - 130.).min(174.))]
                    .align_y(Center).spacing(8));
                {
                    if s.files.len() > 1 || !s.files.is_empty() && !s.files.contains_key(&s.file) {
                        list = list.push(file_selector());
                    }
                    list=list.push(w::text_editor(&s.editor).padding(11).style(edit_style)
                        .placeholder(translate("Paste a Python scene here…"))
                        .height((height*0.46).clamp(155.,760.))
                        .font(iced::Font::MONOSPACE).size(13)
                        .on_action(|a| M::Scene(A::Edit(a))));
                    if !s.history.is_empty() {
                        list=list.push(control("Restore previous draft", A::Restore, 1));
                    }
                    if s.classes.len()>1 {
                        list=list.push(w::pick_list(s.classes.clone(),s.entry.clone(),|name|M::Scene(A::SelectClass(name)))
                            .text_shaping(Shaping::Advanced).style(select_style).placeholder(translate("Choose a scene")).width(Fill));
                    }
                    if let Some(video)=e.export.configuration().ok().and_then(|(p,_)|p.video)
                        && video.fps.denominator.get()!=1 {
                        list=list.push(checkbox("Conform to the project frame rate",s.conform==Some(video.fps))
                            .on_toggle(|v|M::Scene(A::Conform(v))));
                    }
                    list = list.push(row![
                        control("Import .py", A::Start(J::Import), 1),
                        control("Import folder", A::Start(J::Folder), 1)
                    ].spacing(8)).push(control("Advanced", A::Expand, 1));
                    if !busy {
                        let ready = (has_source || preview.is_some()) && (s.classes.len() <= 1 || s.entry.is_some());
                        footer = footer.push(control("Render preview", A::SavePreview, 2)
                            .on_press_maybe(ready.then_some(M::Scene(A::SavePreview))));
                    }
                }
            } else {
                if s.manual {
                    if s.candidate.is_none() {
                        list = list.push(control("Back to script", A::Expand, 1));
                    }
                } else {
                    list=list.push(prompt()).push(control("Back to chat",A::Expand,1))
                        .push(control("AI settings", A::OpenSettings, 1))
                        .push(checkbox("Use OpenAI in the cloud",s.cloud).on_toggle(|v|M::Scene(A::Cloud(v))));
                }
                if !s.manual && chat_status.is_none() {
                    list = list
                        .push(hint("OpenAI API billing is separate from ChatGPT."))
                        .push(hint(creator_broker::cc_157::OPENAI_URL))
                        .push(text_input("Model ID", &s.model).style(input_style).padding(9).on_input(|v| M::Scene(A::Model(v))))
                        .push(hint(
                            "OpenAI receives your prompt and the items you select below.",
                        ));
                    if s.parked.as_deref().unwrap_or(v).sequence && v.range.is_some() && !e.session.transcript.is_empty() {
                        list = list.push(control(
                            "Copy timed words into prompt",
                            A::Start(J::Cues),
                            1,
                        ));
                    }
                    list = list.push(
                        checkbox(if s.candidate.is_some() { "Include proposed code" } else { "Include current code" }, s.share_source)
                            .on_toggle(|v| M::Scene(A::ShareSource(v))),
                    );
                    if s.vision && e.session.project.is_some() && s.verified_model.as_deref()==Some(s.model.trim())
                        && let Some(frame@w::image::Handle::Rgba{..})=s.shared_frame.as_ref().or_else(||s.parked.as_deref().unwrap_or(v).picture.as_ref()) {
                        list=list.push(checkbox("Include this frame once",s.shared_frame.is_some())
                            .on_toggle(|on|M::Scene(A::ShareFrame(on))))
                            .push(w::image(frame.clone()).height(124).width(Fill).content_fit(iced::ContentFit::Contain));
                    }
                    if s.share_source {
                        list=list.push(scroll_area(w::text(s.candidate.clone().unwrap_or_else(||s.editor.text())).shaping(Shaping::Advanced)
                            .font(iced::Font::MONOSPACE).size(12)).height(128));
                    }
                    if s.share_source && let Some(name) = &s.entry {
                        list = list.push(hint(format!("Include selected scene class · {name}")));
                    }
                    if let Some((a, b, _)) = v.range
                        && let Some(video) = e.export.configuration().ok().and_then(|(p, _)| p.video)
                        && let Some((_, rev)) = e.session.project
                    {
                        list = list
                            .push(
                                checkbox("Include range and output settings", s.share_range)
                                    .on_toggle(|v| M::Scene(A::ShareRange(v))),
                            )
                            .push(hint(format!(
                                "{}–{} · {}×{} · {}/{} fps · {} · revision {}",
                                time(a),
                                time(b),
                                video.width,
                                video.height,
                                video.fps.numerator,
                                video.fps.denominator,
                                video.color_space,
                                rev
                            )));
                    }
                    if let Some(issue) = &s.diagnostic {
                        list = list.push(hint(issue.clone())).push(control("Add diagnostic to Describe", A::Repair, 1));
                    }
                    if s.candidate.is_none() {
                        list = list.push(control("Send to OpenAI", A::Start(J::Write), 2));
                    } else if s.share_source {
                        list = list.push(control("Ask OpenAI to revise", A::Start(J::Write), 2));
                    }
                }
                if let Some(candidate) = &s.candidate {
                    list = list
                        .push(title("Proposed code"));
                    if !s.classes.is_empty() {
                        list = list.push(w::pick_list(s.classes.clone(), s.entry.clone(), |v| M::Scene(A::SelectClass(v)))
                            .text_shaping(Shaping::Advanced).style(select_style).placeholder(translate("Choose a scene")).width(Fill));
                    }
                    list = list
                        .push(
                            column![hint("– – – – – – – – – – – – – – – – – –"),
                                scroll_area(w::text(candidate).shaping(Shaping::Advanced).font(iced::Font::MONOSPACE).size(13)).height(240),
                                hint("– – – – – – – – – – – – – – – – – –")].spacing(3),
                        )
                        .push(
                            row![
                                control("Discard", A::Discard, 1),
                                control("Use & save", A::Accept, 1),control("Use & preview",A::SavePreview,2)
                            ]
                            .spacing(6),
                        );
                }
                list = list
                    .push(w::horizontal_rule(1)).push(title("Scene files"))
                    .push(row![
                        control("Blank scene", A::Blank, 1),
                        control("Title", A::Template, 1),
                        control("Waves", A::HarmonicDemo, 1)
                    ].spacing(6))
                    .push(
                        row![
                            control("Import folder", A::Start(J::Folder), 1),
                            control("Import .py", A::Start(J::Import), 1)
                        ]
                        .spacing(6),
                    )
                    .push(hint("My graphics"));
                if !e.session.scene_placements.is_empty() {
                    let ids=e.session.scene_placements.keys().copied().collect::<Vec<_>>();
                    let clip=s.clip.filter(|id|ids.contains(id));
                    list=list.push(hint("Animation clip on timeline"))
                        .push(w::pick_list(ids,clip,|id|M::Scene(A::Clip(id))).style(select_style).placeholder(translate("Choose clip number")).width(Fill));
                    if let Some(id)=clip {
                        list=list.push(control("Reopen clip source",A::ReopenSource,1));
                        if e.session.splices.iter().flat_map(|v|v.iter()).any(|p|p.id==id && p.lanes==4) {
                            for (axis,label) in ["Horizontal","Vertical"].into_iter().enumerate() {
                                let value=s.position[axis];
                                list=list.push(hint(format!("{label} offset · {value}%")))
                                    .push(w::slider(-100i16..=100,value,move|x|M::Scene(A::Position(axis,x))).width(Fill));
                            }
                            list=list.push(control("Apply position",A::ApplyPosition,1));
                        }
                    }
                }
                if !s.resources.is_empty() {
                    list=list.push(hint(format!("{} project images · resolve relative to __file__",s.resources.len())));
                    list=list.push(w::scrollable(w::column(s.resources.keys().map(|path|hint(path.clone()).into()))).height(65));
                }
                list = list.push(file_selector());
                {
                    list = list
                        .push(
                            w::text_editor(&s.editor).padding(11).style(edit_style)
                                .placeholder(translate("Paste your ManimGL script here…"))
                                .height(235)
                                .font(iced::Font::MONOSPACE)
                                .size(13)
                                .on_action(|a| M::Scene(A::Edit(a))),
                        )
                        .push(
                            row![
                                control("Save copy", A::Start(J::Export), 1)
                            ]
                            .spacing(6),
                        );
                }
                if !s.history.is_empty() {
                    list = list.push(control("Restore previous draft", A::Restore, 1));
                }
                if s.candidate.is_none() {
                    if !s.classes.is_empty() {
                        list = list.push(w::pick_list(s.classes.clone(), s.entry.clone(), |v| M::Scene(A::SelectClass(v)))
                            .text_shaping(Shaping::Advanced).style(select_style).placeholder(translate("Choose a scene")).width(Fill));
                    }
                    list = list.push(row![control("Save revision",A::SaveRevision,1),
                        control("Render preview",A::SavePreview,2)].spacing(6));
                }
                if let Some((a,b,_))=v.range {
                    list=list.push(hint(format!("{}–{} · Fit to whole frames inside the range",time(a),time(b))))
                        .push(pick_list(["Authored duration","Retime to range","Trim end to range","Hold last frame"],
                            Some(s.fit.unwrap_or("Authored duration")),|value|M::Scene(A::Fit(value))).style(select_style).width(Fill));
                }
                if let Some(video)=e.export.configuration().ok().and_then(|(p,_)|p.video)
                    && video.fps.denominator.get()!=1 {
                    let native=(video.fps.numerator.get() as f64/video.fps.denominator.get() as f64).round();
                    list=list.push(checkbox(format!("Conform {native} fps to {}/{} fps",video.fps.numerator,video.fps.denominator),s.conform==Some(video.fps))
                        .on_toggle(|v|M::Scene(A::Conform(v))));
                }
                list=list.push(hint("Silent local preview. Deployment renders at project quality."));
                if s.movie.is_some() && let Some(id)=s.clip.filter(|id|e.session.scene_placements.contains_key(id)) {
                    list=list.push(hint(format!("Keep the duration and position of clip #{id}.")))
                        .push(control("Replace selected clip",A::ReplaceClip,1));
                }
                list=list.push(hint("Revisions include all open Python files. Save before switching projects."));
            }
            let mut destinations=vec![String::from("New Video layer")];
            let mut rows=vec![None];
            for (id,label,role) in e.session.rows.iter() {
                if *role=="Video" {
                    rows.push(Some(id.saturating_sub(2) as u32));
                    destinations.push(format!("Overlay  ·  #{id}  {label}"));
                }
            }
            let selected=rows.iter().position(|r|*r==s.target).map(|i|destinations[i].clone());
            let choices=destinations.clone();
            let target=pick_list(destinations,selected.clone(),move|label|{
                let i=choices.iter().position(|n|n==&label).unwrap_or(0);
                M::Scene(A::Target(rows[i]))
            }).placeholder(translate("Choose a layer")).style(select_style).text_size(13).width(Fill);
            let rendering = s.operation==Some(J::Render);
            let mut header = row![text("Animation Studio").size(if compact {17} else {19})]
                .align_y(Center).spacing(12.);
            if width >= 790. && let Some(name) = s.entry.as_deref() {
                header = header.push(hint(short(name, 30)));
            }
            header = header.push(horizontal_space());
            if width >= 600. {
                header = header.push(hint(format!("Timeline  {}", time(anchor))));
            }
            header = header.push(button(row![glyph("Back").width(15).height(15),
                    text(if rendering {"Run in background"} else {"Back to timeline"}).size(13)]
                    .spacing(8).align_y(Center)).padding([8,14])
                .style(|t, status| style(t, 1, status))
                .on_press_maybe((!busy || rendering).then_some(M::Scene(A::CloseStudio))));
            let mut stage=column![].spacing(if compact {8.} else {12.});
            let mut target = Some(target);
            if preview.is_some() && stage_width < 460. {
                stage = stage.push(target.take().unwrap());
            }
            let meter=|| {
                // CC-147. Center the widgets, keeping each text origin at its
                // left edge so partial redraws include the whole status line.
                let mut pane=column![].spacing(10).align_x(Center).width(Fill);
                // Snapshot the worker counters before formatting or laying out widgets.
                let Some((phase,frames,expected,copied,started,route,parts,ready,units))=s.progress.as_ref().and_then(|p|{
                    let p = p.try_lock().ok()?;
                    let parts = p.segments.len();
                    let (ready, units) = p.segments.iter().fold((0usize, 0u64), |(ready, units), segment| {
                        if segment.media.is_some() {
                            (ready + 1, units + 1000)
                        } else {
                            let drawn = (segment.frames * 1000).checked_div(segment.expected).unwrap_or(0);
                            (ready, units + drawn.min(999))
                        }
                    });
                    let route=if p.workers>0 {
                        let mut info=format!("{}  ·  {} render worker{}",p.renderer,p.workers,if p.workers==1{""}else{"s"});
                        if parts>0 { info.push_str(&format!("  ·  {ready}/{parts} verified  ·  {} reused",p.reused)); }
                        Some(info)
                    } else {None};
                    Some((p.phase,p.frames,p.expected,p.copied,p.started,route,parts,ready,units))
                }) else {return pane};
                let elapsed=s.started.map_or(0,|start|start.elapsed().as_secs());
                let clock=|secs:u64|format!("{}:{:02}",secs/60,secs%60);
                let (step,description)=match phase {
                    "Verifying the local runtime"=>(1,"Checking the local animation tools."),
                    "Starting the local renderer"=>(1,"Loading the renderer and its dependencies."),
                    "Checking GPU rendering"=>(1,"Checking that the graphics device can draw inside the isolated renderer."),
                    "Assembling animation segments"=>(3,"Joining verified sections in scene order."),
                    "Calculating scene timing"=>(1,"Counting frames and calculating the scene duration."),
                    "Rendering frames"=>(2,"Drawing the animation at project quality."),
                    "Checking rendered frames"=>(3,"Checking the rendered movie for missing or invalid frames."),
                    "Encoding the transparent movie"=>(3,"Encoding the movie with transparency for the editor."),
                    "Verifying frame rate and duration"=>(3,"Checking the final timing against the project settings."),
                    "Preparing playback"=>(3,"Preparing frames for smooth playback in the editor."),
                    "Saving animation media"=>(4,"Copying the verified movie into the project."),
                    "Checking the saved movie"=>(4,"Checking the saved copy before placing the clip."),
                    "Updating the timeline"=>(4,"Checking the placement and saving the timeline edit."),
                    _=>(1,"Checking the animation."),
                };
                if s.deploy.is_some() {
                    let mut steps=row![].spacing(8);
                    for (i,name) in ["Prepare","Render","Verify","Place"].into_iter().enumerate() {
                        let active=i+1==step;
                        let label=text(format!("{}  {name}",i+1)).size(13)
                            .style(move |t|w::text::Style{color:Some(tone(t,if active {iced::color!(0x5ce4e3)}else{SUB}))});
                        steps=steps.push(column![label,w::progress_bar(0.0..=1.0,if i<step {1.}else{0.}).height(3)].spacing(6).align_x(Center).width(Fill));
                    }
                    pane=pane.push(steps).push(vertical_space().height(8));
                }
                let seconds=started.elapsed().as_secs_f64();
                let (value,total,detail,work)=if let Some((done,total))=copied {
                    (done,total,format!("{:.1} / {:.1} MB",done as f64/1e6,total as f64/1e6),"to copy")
                } else if step==2 && parts>0 {
                    (units,parts as u64*1000,format!("{frames} frames"),"for remaining sections")
                } else if step==2 {
                    let detail=if expected>0 && frames<=expected {
                        format!("{frames} of ~{expected} frames")
                    } else {format!("{frames} frames")};
                    (frames,expected,detail,"to render")
                } else {
                    (0,0,String::new(),"")
                };
                let measured=total>0 && value<total && (parts==0 || value>0 || copied.is_some());
                let fraction=value as f64/total.max(1) as f64;
                let heading=if measured && step==2 && parts>0 {format!("{phase}  ·  {}% of sections verified",ready*100/parts)}
                    else if measured {format!("{phase}  ·  {}%",(fraction*100.) as u32)}else{phase.into()};
                pane=pane.push(text(heading).size(if s.deploy.is_some(){21}else{15})
                    .style(|t|w::text::Style{color:Some(tone(t,iced::color!(0x5ce4e3)))}));
                if s.deploy.is_some() {pane=pane.push(hint(description));}
                if let Some(info)=route {pane=pane.push(hint(info));}
                if measured {
                    pane=pane.push(w::progress_bar(0.0..=1.0,fraction as f32).height(8));
                } else {
                    // Redraw only the indicator while the worker has no reliable total.
                    pane = pane.push(modal_card::loading_bar(e.modal.reduced));
                }
                let eta=if measured && value>=12 && seconds>=1. && (parts==0 || ready>0) {
                    format!("About {} {work}",clock((seconds*(1./fraction-1.)).ceil() as u64))
                } else if step==1 {"Estimating render time…".into()}
                else if step==2 && measured {"Measuring render speed…".into()}
                else {String::new()};
                let time=format!("{} elapsed",clock(elapsed));
                pane.push(hint([detail,eta,time].into_iter().filter(|v|!v.is_empty()).collect::<Vec<_>>().join("  ·  ")))
            };
            if let Some(intent)=s.deploy {
                let destination=match intent {
                    None=>"Replace selected clip".to_owned(),
                    Some(false)=>"New Video layer".to_owned(),
                    Some(true)=>selected.unwrap_or_else(||"Graphics layer".into()),
                };
                let format=s.movie.as_ref().map(|m|{
                    let b=&m.binding;
                    let (w,h,fps)=m.draft_for.as_ref().map_or((b.width,b.height,b.fps as f64/b.fps_denominator as f64),
                        |(w,h,r)|(*w,*h,r.numerator.get() as f64/r.denominator.get() as f64));
                    format!("{w} × {h}  ·  {fps:.2} fps")
                }).unwrap_or_default();
                let content=column![glyph("Animation studio").width(52).height(52),
                    text("Deploying to timeline").size(24),
                    hint(format!("{destination}  ·  {format}")),
                    vertical_space().height(6),meter()].spacing(14).align_x(Center);
                stage=stage.push(container(scroll_area(container(container(content).max_width(560)).padding(18).center_x(Fill)))
                    .center_x(Fill).center_y(Fill).style(quiet));
            } else if let Some((index,_))=&s.live {
                let status=if v.playing {"Playing verified preview"}else{"Buffering next section"};
                stage=stage.push(row![title(status),horizontal_space(),hint(format!("Section {}",index+1))])
                    .push(meter());
                let picture:El=if let Some(frame)=&v.picture {
                    w::image(frame.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Contain).into()
                } else {hint("Preparing playback…").into()};
                stage=stage.push(container(picture).center_x(Fill).center_y(Fill).style(quiet));
            } else if let Some(image)=preview {
                if s.placement_failed {
                    stage=stage.push(text(format!("Couldn’t add the animation. {}",s.note)).size(14).color(iced::color!(0xffb692)));
                }
                if s.progress.is_some() {stage=stage.push(meter());}
                let position=s.position;
                let background=video.then(||v.picture.clone()).flatten();
                let movie=s.movie.as_ref().unwrap();
                let aspect=movie.binding.width as f32/movie.binding.height as f32;
                let backdrop=e.preview_backdrop.map(|g|Color::from_rgb8(g,g,g));
                let surface=w::responsive(move|size|{
                    let w=size.width.min(size.height*aspect).max(1.);
                    let h=w/aspect;
                    let layer=SceneStage{shape:Size::new(16.,9.),image:image.clone(),position,scale,canvas:None,ghost:None};
                    let base:El=if let Some(bg)=&background {
                        w::image(bg.clone()).width(Fill).height(Fill).content_fit(iced::ContentFit::Contain).into()
                    } else {Space::new(Fill,Fill).into()};
                    let picture:El=if video {
                        stack![base,canvas(layer).width(Fill).height(Fill)].width(w).height(h).into()
                    } else {
                        w::image(image.clone()).width(w).height(h).content_fit(iced::ContentFit::Contain).into()
                    };
                    container(container(picture).style(move |_|container::Style::default().background(backdrop.unwrap_or(iced::color!(0x101a27)))))
                        .center_x(Fill).center_y(Fill).into()
                });
                let playing=v.playing;
                let seek=w::slider(0.0..=duration as f64,elapsed as f64,move|value|{
                    let tick=(value as i64).min(duration-1);
                    M::PointerScrub(origin+tick/800*800)
                }).on_release(M::ReleaseScrub);
                let place=A::Place(video);
                let picture=container(surface).width(Fill).height(Fill).padding(8).style(move |t|
                    backdrop.map_or_else(||quiet(t),|color|face(color, LINE, 10., 1.)));
                let bar=row![tool(if playing {"Pause"}else{"Play"},M::PlayPause,true,34.),
                    seek,hint(format!("{}  /  {}",time(elapsed),time(duration)))].spacing(12).align_y(Center);
                stage=stage.push(monitor(e, stack![picture], bar.into(), stage_width, elapsed, duration, v.hovering && (!video || playing), true));
                // CC-147. Link the filmstrip to the same verified movie and
                // transport as the viewer. Scrolling or seeking needs no second
                // decoder. Keep a bounded number of stationary hit targets.
                if height >= (if video { 740. } else { 570. }) && movie.preview.len() > 1 && stage_width >= 320. {
                    let timed = !movie.sections.is_empty();
                    let count = if timed { movie.sections.len() } else { movie.preview.len() };
                    let limit = ((stage_width / 130.) as usize).clamp(3, 6);
                    let slots = count.min(if movie.harmonic_demo { 4 } else { limit });
                    let active = if timed {
                        movie.sections.partition_point(|&frame| frame <= current_frame).saturating_sub(1)
                    } else {
                        (current_frame / movie.step) as usize
                    };
                    let labels = ["Two waves", "Phase shift", "Harmonic knot", "Final orbit"];
                    let captions = height >= (if video { 810. } else { 660. }) && stage_width / slots as f32 >= 122.;
                    let mut strip = row![].spacing(7);
                    for i in 0..slots {
                        let first = i * count / slots;
                        let next = (i + 1) * count / slots;
                        let start = if timed { movie.sections[first] } else { first as u64 * movie.step };
                        let end = if timed {
                            movie.sections.get(next).copied().unwrap_or(movie.binding.frames)
                        } else {
                            (next as u64 * movie.step).min(movie.binding.frames)
                        };
                        let tick = (start * 48000 * u64::from(movie.binding.fps_denominator))
                            .div_ceil(u64::from(movie.binding.fps)) as i64;
                        let selected = (first..next).contains(&active);
                        let label = if duration < 10 * 48000 {
                            format!("{:.2}s", tick as f64 / 48000.)
                        } else {
                            format!("{:02}:{:02}", tick / 2_880_000, tick / 48000 % 60)
                        };
                        // Avoid using the blank first frame of a fade as its
                        // poster. Clicks always seek to the start, even when
                        // the displayed sample is from inside the section.
                        let sample = if timed { (start + (end - start) / 2) / movie.step }
                            else { first as u64 };
                        let thumb = w::image(movie.preview[sample as usize].clone()).width(Fill)
                            .height(if compact {36.} else if captions {64.} else {50.})
                            .content_fit(iced::ContentFit::Cover);
                        let mut card = column![stack![thumb, container(container(text(label).size(11))
                            .padding([2,5]).style(quiet)).padding(4)]].width(Fill);
                        if captions && timed {
                            let caption = if movie.harmonic_demo { labels[first].to_owned() }
                                else if first + 1 == next { format!("Section {}", first + 1) }
                                else { format!("Sections {}–{next}", first + 1) };
                            card = card.push(container(text(caption).size(12)).padding([4, 6]));
                        }
                        strip = strip.push(button(card)
                            .width(Fill).padding(3)
                            .style(move |theme, status| {
                                let mut base = style(theme, 1, status);
                                let line = if selected || matches!(status, button::Status::Pressed) {tone(theme, CYAN)}
                                    else if matches!(status,button::Status::Hovered) {tone(theme, SUB)}
                                    else {tone(theme, LINE)};
                                base.border = Border::default().rounded(9).color(line).width(if selected {2.} else {1.});
                                base
                            }).on_press(M::Scrub(origin + tick.min(duration-1))));
                    }
                    stage=stage.push(strip);
                }
                if video {
                    stage=stage.push(row![hint(format!("Size   {scale}%")),w::slider(10u16..=200,scale,move|n|M::Scene(A::Transform(position,n))),
                        pill("Reset",M::Scene(A::Transform([0,0],100)),1)].spacing(12).align_y(Center));
                }
                if let Some(status) = v.status.or(video.then_some("Drag to move or resize the overlay.")) {
                    stage=stage.push(hint(status));
                }
                if video {
                    stage=stage.push(checkbox("Attach to recording · follow its timing and zoom",s.follow_recording)
                        .on_toggle(|on|M::Scene(A::FollowRecording(on))));
                }
                let sounds=std::iter::once(("Silent".to_owned(),None)).chain(e.session.items.iter()
                    .filter(|a|a.source_id.is_some() && a.unavailable.is_none() && a.streams.iter().any(|stream|stream.kind=="audio"))
                    .map(|a|(a.name(),a.source_id))).collect::<Vec<_>>();
                if sounds.len()>1 || s.soundtrack.is_some(){
                    let labels=sounds.iter().enumerate().map(|(i,(name,_))|format!("{i} · {name}")).collect::<Vec<_>>();
                    let selected=sounds.iter().position(|(_,id)|*id==s.soundtrack).map(|i|labels[i].clone());
                    stage=stage.push(row![hint("Separate audio · trim to scene"),w::pick_list(labels,selected,move|name:String|{
                        let key=name.split_whitespace().next().and_then(|i|i.parse::<usize>().ok()).and_then(|i|sounds.get(i)).and_then(|v|v.1);
                        M::Scene(A::Soundtrack(key))
                    }).text_shaping(Shaping::Advanced).style(select_style).text_size(13)].spacing(10));
                }
                let add=control("Deploy to timeline",place,2)
                    .on_press_maybe((!busy && s.candidate.is_none() && s.movie.as_ref().is_some_and(|m|
                        !s.edited_script && s.community==m.community && e.session.project.is_some_and(|p|p.0==m.project) && e.session.animation.as_deref()==Some(&m.binding.sources))).then_some(M::Scene(A::Place(video))));
                if let Some(target)=target {
                    stage=stage.push(row![container(target).width(Fill),add.width(179)].spacing(12).align_y(Center));
                } else {
                    stage=stage.push(add);
                }
            } else if !busy && !s.shelf && (!s.expanded || s.manual) && !has_source
                && s.candidate.is_none() && s.note.is_empty() && s.diagnostic.is_none()
                && let Some(poster) = WAVES_POSTER.get()
            {
                // CC-147. A template is intentionally distinct from a verified
                // movie. Opening the example only loads the editable script.
                let still = w::image(poster.clone()).width(Fill).height(Fill)
                    .content_fit(iced::ContentFit::Contain);
                let badge = container(text("ManimGL demo").size(12))
                    .padding([5, 10]).style(quiet);
                let cover = stack![still, container(badge).padding(12)];
                let label = column![text("Harmonic motion").size(if compact {16} else {19}),
                    hint("4 chapters  ·  24 seconds")].spacing(3).width(Fill);
                let open = control("Open waves demo", A::HarmonicDemo, 2).width(152);
                let caption: El = if stage_width >= 350. {
                    row![label, open].spacing(12).align_y(Center).into()
                } else {
                    column![label, open].spacing(8).into()
                };
                stage = stage.push(container(column![cover, container(caption).padding([8, 12])].spacing(4))
                    .width(Fill).height(Fill).padding(8)
                    .style(|t| surface(t, iced::color!(0x060d21), LINE, 16., 1., false)));
            } else {
                let (heading, detail)=if busy {
                    (if s.deploy.is_some() {"Preparing timeline animation"}else{"Preparing your preview"},s.note.clone())
                } else if !s.note.is_empty() {
                    ("Animation preview",s.note.clone())
                } else if s.shelf {
                    ("Script library", "Open a saved script in Manual to edit or preview it.".into())
                } else if s.manual || s.expanded {
                    ("Local preview", "Select Render preview to check your script and play the animation here.".into())
                } else {
                    ("Preview", "Describe an idea or open a Python script.".into())
                };
                let mut empty=column![glyph("Animation studio").width(46).height(46),
                    title(heading)].spacing(12).align_x(Center);
                if !detail.is_empty() {
                    empty = empty.push(hint(detail));
                }
                if busy {
                    empty = empty.push(meter());
                } else if !s.shelf && !s.expanded && !has_source && s.candidate.is_none() && s.note.is_empty() {
                    empty = empty.push(control("Open waves demo",A::HarmonicDemo,1).width(170));
                }
                stage=stage.push(container(scroll_area(container(container(empty).max_width(450)).padding(16).center_x(Fill)))
                    .center_x(Fill).center_y(Fill).style(|t|surface(t,iced::color!(0x071825),LINE,16.,1.,false)));
            }
            let current=if s.shelf {2} else {usize::from(s.manual)};
            let tab = |name, i: usize, action: A, enabled: bool| {
                pill(name, M::Scene(action.clone()),0).width(Fill)
                    .on_press_maybe(enabled.then_some(M::Scene(action)))
                    .style(move |t, status| {
                        if mono(t) || t.palette().primary==RED {
                            return style(t,if i==current {2} else {0},status);
                        }
                        let mut base=style(t,0,status);
                        base.background=match status {
                            button::Status::Pressed=>Some(Color::BLACK.scale_alpha(0.2).into()),
                            button::Status::Hovered=>Some(Color::WHITE.scale_alpha(0.08).into()),
                            _=>None,
                        };
                        base.border=Border::default().rounded(20.);
                        base.text_color=if i==current {Color::WHITE} else if enabled {INK} else {SUB};
                        base
                    })
            };
            let can_switch=!busy && (!s.shelf || s.library_job.is_none());
            let chat_tab = w::mouse_area(tab("ChatGPT", 0, A::Manual(false), can_switch && chat_status.is_none()))
                .on_enter(M::Scene(A::HoverChatTab(true)))
                .on_exit(M::Scene(A::HoverChatTab(false)));
            let modes=row![
                chat_tab,
                tab("Manual",1,A::Manual(true),can_switch),
                tab(if side < 340. {"Library"} else {"Script library"},2,A::Shelf,s.library_job.is_none())
            ];
            let cell=(side - 2.*inset - 10.) / 3.;
            let x=e.modal.studio_highlight*cell;
            let track=container(container(Space::new(Fill,33)).width(cell).style(|t| {
                if mono(t) || t.palette().primary==RED {return container::Style::default();}
                face(blend(iced::color!(0x6170ff), iced::color!(0x0fa5fa)),Color::TRANSPARENT,20.,0.)
            })).padding(iced::Padding::new(0.).left(x)).width(Fill);
            let tabs=container(stack![track,modes]).padding(4)
                .style(|t|surface(t,iced::color!(0x061724),LINE,24.,1.,false));
            let spacing = if compact {10.} else {14.};
            let mut heading = row![glyph("Animation studio").width(19).height(19),
                text("Animation assistant").size(16)].spacing(9).align_y(Center);
            if chat_status.is_some() {
                // Keep the settings destination accessible without hover.
                heading = heading.push(horizontal_space())
                    .push(control("AI settings", A::OpenSettings, 0).width(80));
            }
            let mut content = stack![column![tabs,
                scroll_area(list.padding(iced::Padding::new(0.).right(6)))
                    .id(w::scrollable::Id::new("animation-authoring")).height(Fill),
                footer
            ].spacing(spacing).width(Fill).height(Fill)];
            if let Some(reason) = chat_status && (s.chat_tab_hovered || s.chat_tip_hovered) {
                // The tab starts after 4 px of padding and is 33 px tall.
                // No dead space between hover targets. The real link receives
                // pointer events without moving the script editor underneath.
                let link = button(row![text("Open AI settings").size(13),
                    glyph("Go to").width(14).height(14)].spacing(7).align_y(Center))
                    .padding([6, 10]).style(|t, status| style(t, 1, status))
                    .on_press_maybe((!busy).then_some(M::Scene(A::OpenSettings)));
                let tip = container(column![text(reason).size(14), link].spacing(8))
                    .width(Fill).max_width(280).padding(12)
                    .style(|t| surface(t, PANEL, tone(t, CYAN), 12., 1., true));
                let hover = w::mouse_area(opaque(tip))
                    .on_enter(M::Scene(A::HoverChatTip(true)))
                    .on_exit(M::Scene(A::HoverChatTip(false)));
                content = content.push(container(hover).padding(iced::Padding::new(0.).top(37.)));
            }
            let chat = column![heading, content].spacing(spacing).width(Fill).height(Fill);
            let assistant=container(chat).padding(inset).width(side).height(Fill)
                .style(|t|surface(t,iced::color!(0x0a1e30),LINE,16.,1.,false));
            let body=row![assistant,stage.width(Fill).height(Fill)].spacing(inset).height(Fill);
            return container(column![header,body].spacing(inset)).padding(inset)
                .width(width).height(height).style(panel).into();
        }
        // CC-53. Every chooser destination leads to an editor or an
        // explicit draft. No action commits the proposed scope on entry.
        P::Action(_,"CC-102")=>{
            let book=&e.session.layouts_v1;
            let dims=if book.size==[0;2]{[1920,1080]}else{book.size};
            if e.session.frame_recipe.as_ref().is_some_and(|f|f.fill || f.crop!=[0;4]){
                list=list.push(hint("Fill or crop is active. Check the edges of the copy or choose Fit in Background."));
            }
            let margin=if dims[0]<dims[1]{0.1}else{0.05};
            if e.session.poses.values().any(|v|{let [x,y,w,h]=v.rect;x<margin || y<margin || x+w>1.-margin || y+h>1.-margin}) {
                list=list.push(hint("Graphics extend outside the safe area. Review their positions."));
            }
            list=list.push(title("Project layouts")).push(hint(format!("Active · {} × {}",dims[0],dims[1])))
                .push(hint("Create a copy and reflow unpinned graphics. Review safe areas before export, especially with Fill or a crop."));
            let source=e.session.splices.iter().flat_map(|v|v.iter()).filter(|p|p.lanes&1!=0)
                .find_map(|p|e.session.source_index.get(&p.source).and_then(|&i|e.session.items.get(i)))
                .or_else(||e.session.selected.and_then(|i|e.session.items.get(i)));
            if let Some(a)=source{
                list=list.push(pill("Source",M::Layout([a.width/2*2,a.height/2*2],None,true,None),1).width(Fill));
            }
            for (label,size) in [("Landscape · 16:9",[1920,1080]),("Portrait · 9:16",[1080,1920]),("Square · 1:1",[1080,1080]),("Feed · 4:5",[1080,1350]),("Classic · 4:3",[1440,1080])]{
                list=list.push(pill(label,M::Layout(size,None,true,None),1).width(Fill));
            }
            list=list.push(row![text_input("Width",&e.export.width).on_input(|s|M::Export(crate::export::Msg::Text("width",s))),
                text_input("Height",&e.export.height).on_input(|s|M::Export(crate::export::Msg::Text("height",s)))].spacing(5))
                .push(pill("Custom copy",M::Layout([e.export.width.parse().unwrap_or(0),e.export.height.parse().unwrap_or(0)],None,true,None),1).width(Fill))
                .push(pill("Duplicate as is",M::Layout(dims,None,false,None),1).width(Fill))
                .push(title("Caption position"))
                .push(row![pill("Top",M::Layout(dims,None,false,Some([50,14])),1),pill("Bottom",M::Layout(dims,None,false,Some([50,86])),1)])
                .push(title("Switch layout"));
            for (i,layout) in book.saved.iter().enumerate(){
                list=list.push(button(text(format!("#{} · {} × {}",i+1,layout.size[0],layout.size[1]))).on_press(M::Layout(layout.size,Some(i),false,None)).width(Fill));
            }
        }
        P::Action(mode,"CC-97")=>{
            if let Some(id)=v.piece && let Some(p)=e.session.splices.iter().flat_map(|v|v.iter()).find(|p|p.id==id && p.lanes==4){
                let edit=move |key,n|M::CanvasEdit(id,key,n);
                let m=e.session.poses.get(&id).and_then(|v|v.motion).unwrap_or([0,0,0,400,400,-25,0,100,100,1]);
                for (label,key,i,choices) in [
                    ("Enter","enter",0,&["None","Fade","Slide","Slide + fade","Pop","Gentle zoom","Rise","Draw","Typewriter"][..]),
                    ("During","during",1,&["Still","Drift","Pulse","Move A to B"][..]),
                    ("Exit","exit",2,&["None","Fade","Slide","Slide + fade","Shrink"][..]),
                    ("Curve","curve",9,&["Linear","Smooth","Ease out"][..])] {
                    list=list.push(title(label)).push(pick_list(choices.iter().copied(),choices.get(m[i] as usize).copied(),
                        move|s|edit(key,choices.iter().position(|v|*v==s).unwrap_or(0) as i32)).width(Fill));
                }
                list=list.push(title("Keyframes")).push(hint(format!("{} to {} · offsets from rest",time(p.start),time(p.start+p.len))));
                for (label,key,i,step) in [("Enter ms","in ms",3,50),("Exit ms","out ms",4,50),("X %","dx",5,5),("Y %","dy",6,5),("Intensity %","strength",7,10),("Pulse / drift speed %","speed",8,10)] {
                    list=list.push(row![hint(format!("{label} {}",m[i])),horizontal_space(),pill("−",edit(key,-step),1),pill("+",edit(key,step),1)].spacing(5));
                }
                if let Some(pose)=e.session.poses.get(&id).filter(|p|p.motion.is_some()){
                    let mut draft=pose.clone();
                    if let Some((target,revision,i,ms))=v.phase_drag && target==id && revision==e.media_revision
                        && let Some(m)=&mut draft.motion{m[3+i]=ms;}
                    if let Ok([a,b])=creator_graphics::cc_098::fit_animation_handles(&Default::default(),&draft,p.len){
                        list=list.push(hint(format!("Enter ends {} · Exit starts {}",time(p.start+a),time(p.start+p.len-b))));
                        for (i,label,d) in [(0,"Enter",a),(1,"Exit",b)] {
                            if m[2*i]==0 {continue;}
                            let max=(p.len/48).max(1);
                            let value=(d/48).min(max);
                            let locked=pose.phase_locks[i];
                            list=list.push(checkbox(format!("{label} {:.1} ms · lock",d as f64/48.),locked)
                                .on_toggle(move |_|edit("phase lock",i as i32)));
                            if !locked {list=list.push(w::slider(0.0..=max as f64,(if i==0{value}else{max-value}) as f64,move |v|
                                M::PhaseDrag(id,i,if i==0{v as i64}else{max-v as i64})).on_release(edit("handle",0)).width(Fill));}
                        }
                    }
                    list=list.push(title("Entrance sound"));
                    if let Some((_,delay))=pose.entrance_sound {
                        list=list.push(row![hint(format!("Offset {} ms",delay/48)),pill("−",edit("sound ms",-10),1),pill("+",edit("sound ms",10),1)])
                            .push(pill("Unlink sound",M::SoundLink(id,None),1).width(Fill));
                    } else if let Some(cuts)=&e.session.splices {
                        for sound in cuts.iter().filter(|s|s.lanes==2 && !cuts.iter().any(|q|q.paired_audio==Some(s.id))) {
                            list=list.push(button(text(format!("Link #{} · {}",sound.id,time(sound.start)))).on_press(M::SoundLink(id,Some(sound.id))));
                        }
                    }
                }
                let target=if mode=="Endpoint"{"Animate"}else{"Endpoint"};
                list=list.push(pill(if mode=="Endpoint"{"Drag rest position"}else{"Drag motion endpoint"},M::Show(P::Action(target,"CC-97")),1).width(Fill))
                    .push(hint("The ghost shows the offset for slide and Move A to B. Exit slides in the opposite direction."))
                    .push(pill("Remove animation",edit("motion",0),1).width(Fill));
            } else {list=list.push(hint("Select an overlay to animate."));}
        }
        P::Action("Position","CC-96")=>{
            list=list.push(title("Overlay layers"));
            for p in e.session.splices.iter().flat_map(|v|v.iter()).filter(|p|p.lanes==4) {
                let locked=e.session.poses.get(&p.id).is_some_and(|v|v.locked);
                list=list.push(button(text(format!("{} #{} · {}",if locked{"Locked"}else{"Layer"},p.id,time(p.start))).size(13)).on_press(M::PickPiece(p.id,p.start,None,false)).width(Fill));
            }
            if let Some(id)=v.piece {
                let state=e.session.poses.get(&id);
                let edit=move|key,n|M::CanvasEdit(id,key,n);
                list=list.push(pill(if state.is_some_and(|p|p.locked){"Unlock"}else{"Lock"},edit("lock",0),1))
                    .push(pill(if state.is_some_and(|p|p.group!=0){"Ungroup"}else{"Join move group"},edit("group",0),1))
                    .push(row![pill("Front",edit("front",0),1),pill("Back",edit("back",0),1)].spacing(5))
                    .push(pill(if state.is_some_and(|p|p.recording.is_some()){"Stay on screen"}else{"Attach to recording"},edit("attach",0),1))
                    .push(hint("Attachment follows camera zoom. It does not track objects."))
                    .push(checkbox("Pin during layout changes",state.is_some_and(|p|p.pinned)).on_toggle(move |_|edit("pin",0)))
                    .push(checkbox("Snap to center and 5% guides",state.is_some_and(|p|p.snap)).on_toggle(move |_|edit("snap",0)));
                let rect=state.map_or([0.,0.,1.,1.],|p|p.rect);
                for (label,key,n,step) in [("X %","x",rect[0]*100.,1),("Y %","y",rect[1]*100.,1),("Width %","zoom",rect[2]*100.,5),("Angle","angle",state.map_or(0.,|p|p.degrees as f32),5)] {
                    list=list.push(row![hint(format!("{label} {n:.1}")),horizontal_space(),pill("−",edit(key,-step),1),pill("+",edit(key,step),1)].spacing(5));
                }
                list=list.push(row![hint(format!("Opacity {}%",100-state.map_or(0,|p|p.transparency))),horizontal_space(),
                    pill("−",edit("alpha",-5),1),pill("+",edit("alpha",5),1)].spacing(5))
                    .push(pill(match state.map_or(0,|p|p.blend){1=>"Blend · Lighten",2=>"Blend · Darken",_=>"Blend · Normal"},edit("blend",0),1));
                for (i,edge) in ["Left","Top","Right","Bottom"].iter().enumerate(){
                    let n=i as i32+1;
                    list=list.push(row![hint(format!("Crop {edge} {}%",state.map_or(0,|p|p.crop[i]))),horizontal_space(),pill("−",edit("crop",-n),1),pill("+",edit("crop",n),1)].spacing(5));
                }
                list=list.push(row![pill("Left",edit("align",-1),1),pill("Center",edit("align",0),1),pill("Right",edit("align",1),1)].spacing(4))
                    .push(pill("Center vertically",edit("center",0),1))
                    .push(pill("Bring back into view",edit("recover",0),1))
                    .push(pill("Reset position",edit("reset",0),1));
            }
        }
        P::Action(name, "CC-96" | "CC-90" | "CC-127" | "CC-93") => {
            let (label,kind)=match name {
                "Pointer"=>("Create pointer arrow","Pointer"),
                "Add impact"=>("Create pulse","Impact"),
                "Pan across"=>("Pan a focus marker","PanMarker"),
                _=>("Create outline","FocusMarker"),
            };
            let width=e.scene.graphic_stroke.unwrap_or(6);
            list=list.push(title(name))
                .push(hint(format!("Graphic stroke · {width} px")))
                .push(w::slider(1u8..=24,width,|n|M::Scene(crate::SceneAction::Outline(n))))
                .push(pill(label,M::Scene(crate::SceneAction::RailGraphic(kind)),2).width(Fill))
                .push(hint("Preview, reposition and resize before adding to the timeline."));
            if name=="Pan across" {
                list=list.push(pill("Pan viewer only",M::Mode(true),1).width(Fill));
            }
            if name=="Add impact" {
                list=list.push(pill("Add sound",M::Upload("audio"),1).width(Fill));
            }
        }
        P::Action(_, "CC-104") => {
            list=list.push(title("Picture in picture"))
                .push(hint("In Record, enable Webcam · PiP and choose a corner before the take."))
                .push(pill("Set up camera",M::Show(P::Record),2).width(Fill))
                .push(pill("Import a video",M::Upload("video"),1).width(Fill));
        }
        P::Action(_, "CC-205") => {
            list=list.push(title("Advanced"))
                .push(pill("Precision edits",open("Precision edits","CC-83"),1).width(Fill))
                .push(pill("Transitions",open("Transitions","CC-89"),1).width(Fill))
                .push(pill("Animation studio",M::Scene(crate::SceneAction::OpenStudio),1).width(Fill));
        }
        P::Action(_, "CC-117") => {
            list = list.push(title("Clean up"))
                .push(pill(ACOUSTIC_TRACING,open(ACOUSTIC_TRACING,"CC-118"),2).width(Fill));
        }
        P::Action(_, "CC-95" | "CC-85" | "CC-99" | "CC-101" | "CC-119" | "CC-128") => {
            let (name,kind) = match e.panel {
                P::Action(_, "CC-119" | "CC-128") => ("Add sound","audio"),
                P::Action(_, "CC-85") => ("Insert clip","video"),
                _ => ("Add graphic","image"),
            };
            if let P::Action(_,"CC-85")=e.panel {
                if let Some(id)=v.piece {
                    let piece=|id:&u64|e.session.splices.as_ref()?.get(*e.session.occurrence_index.get(id)?);
                    list=list.push(title("Connected clips"))
                        .push(pill("Use as group anchor",M::ConnectClip(id,Some(id)),1));
                    if let Some((parent,rev))=v.group_anchor && rev==e.media_revision && parent!=id {
                        list=list.push(hint(format!("Anchor #{parent}"))).push(pill("Follow this moment",M::ConnectClip(id,Some(parent)),2));
                    }
                    if let Some(parent)=e.session.connections.get(&id){
                        if let Some(p)=piece(parent){
                            list=list.push(hint(format!("Group #{parent} · local {:.3} s",(v.position-p.start) as f64/48000.)))
                                .push(pill("Go to parent",M::PickPiece(*parent,p.start,None,false),1));
                        }else{list=list.push(hint("Fixed on timeline"));}
                        list=list.push(pill("Ungroup",M::ConnectClip(id,None),1));
                    }
                    for (&child,&parent) in e.session.connections.iter(){
                        if parent==id && let Some(p)=piece(&child){
                            list=list.push(button(text(format!("Open child #{child}"))).on_press(M::PickPiece(child,p.start,None,false)));
                        }
                    }
                    list=list.push(pill("Stay at this time",M::ConnectClip(id,Some(0)),1));
                }
                for (mode,label) in [("insert","Insert and continue · adds time"),
                    ("trim","Replace range · trim excess"),
                    ("fit","Replace range · fit speed (¼–4×)"),
                    ("gap","Replace range · leave gap if short"),
                    ("over","Show over my narration · keep voice")] {
                    list=list.push(hint(label)).push(row![pill("Picture only",M::PlaceVideo(mode,false),1),
                        pill("With sound",M::PlaceVideo(mode,true),1)].spacing(4));
                }
                list=list.push(hint("Use Position for overlay crop, opacity, order and blending. Sound uses available audio lanes."));
            }
            if let P::Action(tab,"CC-99")=e.panel {
                use creator_contracts::domain::GraphicCard;
                list=list.push(pill("Cards and chapters",open("Chapters","CC-99"),1));
                if tab=="Chapters" {
                    list=list.push(hint("Intro, Ending and Chapter insert time. Other graphics overlay the picture."))
                        .push(text_input("Chapter name",&v.chapter).on_input(M::ChapterTitle))
                        .push(row![pill("Fixed",M::Chapter("fixed",0),1),pill("Follow clip",M::Chapter("follow",0),1)]);
                    for (i,c) in e.session.chapters.iter().enumerate(){
                        list=list.push(row![hint(format!("{} · {}",c.at.map_or_else(||"Missing anchor".into(),time),c.title)),pill("Remove",M::Chapter("remove",i),1)]);
                    }
                    list=list.push(pill("Copy chapter list",M::Chapter("copy",0),1));
                }
                for name in ["Templates","Create","My graphics"] {
                    list=list.push(pill(name,open(name,"CC-99"),if tab==name{2}else{1}).width(Fill));
                }
                if let Some((target,card))=&e.scene.card {
                    let id=*target;
                    let copy=card.clone();
                    let sub=card.clone();
                    list=list.push(title("Edit group"))
                        .push(text_input("Title",&card.title).padding(6).on_input(move |title|M::Card(id,GraphicCard{title,..copy.clone()},false)))
                        .push(text_input("Subtitle or right column",&card.detail).padding(6).on_input(move |detail|M::Card(id,GraphicCard{detail,..sub.clone()},false)));
                    for (label,i,n) in [("Accent",0,card.accent),("Padding",1,card.padding),("Border",2,card.border),("Divider",3,card.divider)] {
                        let c=card.clone();
                        list=list.push(hint(format!("{label} {n}"))).push(w::slider(0..=if i==0{4}else if i==1{90}else{18},n,move |value|{
                            let mut c=c.clone();
                            match i{0=>c.accent=value,1=>c.padding=value,2=>c.border=value,_=>c.divider=value}
                            M::Card(id,c,false)
                        }));
                    }
                    let c=card.clone();
                    list=list.push(checkbox("Crop thumbnail to fill",card.fill).on_toggle(move |fill|M::Card(id,GraphicCard{fill,..c.clone()},false)))
                        .push(pill("No logo or thumbnail",M::Card(id,GraphicCard{thumbnail:None,..card.clone()},false),1).width(Fill));
                    if card.thumbnail.is_some_and(|d|!e.session.items.iter().any(|a|a.source_id==Some(d)&&a.unavailable.is_none())){
                        list=list.push(hint("Missing thumbnail. Reconnect it or remove it."));
                    }
                    for asset in e.session.items.iter().filter(|a|a.source_id.is_some() && a.duration_ms==0 && a.width>0){
                        list=list.push(button(text(format!("Logo · {}",asset.name())).size(13)).on_press(M::Card(id,GraphicCard{thumbnail:asset.source_id,..card.clone()},false)));
                    }
                    list=list.push(pill(if id.is_some(){"Update group"}else{"Add group"},M::Card(id,card.clone(),true),2).width(Fill))
                        .push(hint("Select the group and choose Animate to change the reveal."));
                }
                if tab=="My graphics" {
                    list=list.push(hint("Saved project graphics · edit the original or reuse a copy."));
                    for (&id,pose) in e.session.poses.iter(){
                        if let Some(card)=&pose.card {
                            list=list.push(hint(format!("{} #{id} · {}",card.kind,card.title)))
                                .push(row![pill("Edit",M::Card(Some(id),card.clone(),false),1),pill("Reuse",M::Card(None,card.clone(),true),1)]);
                        }
                    }
                }else{
                    let choices=if tab=="Chapters"{&["Intro","Ending","Chapter","Split comparison","Result"][..]}else if matches!(tab,"Create"|"Shape"|"Text"){
                        &["Arrow","Ring","Steps","Connector","Label","Shape","Highlighter","Underline","Metric","Result"][..]
                    }else{&["Lower third","Headline","Topic ribbon","Up next","Corner mark","Split comparison"][..]};
                    for &kind in choices {
                        let label=match kind {"Arrow"|"Connector"|"Highlighter"|"Underline"|"Shape"|"Ring"=>"","Split comparison"=>"Before",_=>kind};
                        let card=GraphicCard{kind:kind.into(),title:label.into(),detail:if kind=="Split comparison"{"After".into()}else{String::new()},border:8,padding:30,divider:5,..Default::default()};
                        list=list.push(pill(kind,M::Card(None,card,true),1).width(Fill));
                    }
                }
            }
            if matches!(e.panel, P::Action("Text","CC-99")) {
                let action=M::Scene(crate::SceneAction::RailGraphic("Title"));
                list=list.push(title("Title text"))
                    .push(text_input("Enter a title", &e.scene.rail_title)
                        .on_input(|v|M::Scene(crate::SceneAction::RailText(v))).padding(10))
                    .push(pill("Create editable title",action.clone(),2)
                        .on_press_maybe((!e.scene.rail_title.trim().is_empty() && !e.busy).then_some(action)).width(Fill))
                    .push(hint("Edit the local scene, render a preview and drag the title into position."));
            }
            if matches!(e.panel,P::Action(_, "CC-101")) {
                use creator_contracts::domain::FrameRecipe;
                let f=e.session.frame_recipe.clone().unwrap_or(FrameRecipe{inset:8,opacity:100,edge:2,..Default::default()});
                let edit=|v|M::FrameRecipe(Some(v));
                list=list.push(pill("Layouts and safe areas",open("Layouts","CC-102"),2).width(Fill)).push(title("Project frame")).push(hint("These settings also apply to export."));
                for (kind,label) in [(0,"Solid"),(1,"Gradient"),(2,"Wave wallpaper")] {
                    list=list.push(pill(label,edit(FrameRecipe{kind,media:None,..f.clone()}),if f.kind==kind{2}else{1}).width(Fill));
                }
                for a in e.session.items.iter().filter(|a|a.width>0 && a.source_id.is_some()){
                    let name=if a.unavailable.is_some(){"Reconnect"}else if a.duration_ms==0{"Image"}else{"Loop"};
                    list=list.push(button(text(format!("{name} · {}",a.name())).size(13)).on_press(edit(FrameRecipe{kind:3,media:a.source_id,..f.clone()})));
                }
                list=list.push(row![pill("Fit",edit(FrameRecipe{fill:false,..f.clone()}),if !f.fill{2}else{1}),
                    pill("Fill",edit(FrameRecipe{fill:true,..f.clone()}),if f.fill{2}else{1})].spacing(5));
                for (label,key,value,max) in [
                    ("Color",0,f.tint,5),("Opacity",1,f.opacity,100),("Blur",2,f.blur,100),("Padding",3,f.inset,40),
                    ("Radius",4,f.radius,50),("Shadow",5,f.shadow,100),("Border",6,f.stroke,10),("Border color",7,f.edge,5),
                    ("Crop left",8,f.crop[0],45),("Crop top",9,f.crop[1],45),("Crop right",10,f.crop[2],45),("Crop bottom",11,f.crop[3],45)]{
                    let adjust=|sign:i16|{
                        let mut next=f.clone();
                        let n=(i16::from(value)+sign*if max>40{5}else{1}).clamp(0,max) as u8;
                        match key{0=>next.tint=n,1=>next.opacity=n,2=>next.blur=n,3=>next.inset=n,4=>next.radius=n,5=>next.shadow=n,
                            6=>next.stroke=n,7=>next.edge=n,_=>next.crop[key-8]=n}
                        edit(next)
                    };
                    let value=if key==0 || key==7 {["Navy","Black","White","Blue","Rust","Violet"][value as usize].to_string()}else{format!("{value}%")};
                    list=list.push(row![hint(format!("{label} {value}")),horizontal_space(),pill("−",adjust(-1),1),pill("+",adjust(1),1)].spacing(4));
                }
                list=list.push(pill("Remove frame",M::FrameRecipe(None),1).width(Fill));
                list=list.push(title("Viewer background"))
                    .push(row![pill("Black",M::PreviewBackdrop(Some(0)),1).width(Fill),
                        pill("Gray",M::PreviewBackdrop(Some(104)),1).width(Fill)].spacing(4))
                    .push(hint("Black and gray only change the viewer. Import an image or video to use it as a project background."));
            }
            list = list.push(pill(name,M::Upload(kind),2).width(Fill));
            if kind == "image" { list=list.push(pill("Create animation",M::Scene(crate::SceneAction::OpenStudio),1).width(Fill)); }
            if kind == "audio" { list = list
                .push(pill(ACOUSTIC_TRACING,open(ACOUSTIC_TRACING,"CC-118"),1).width(Fill))
                .push(pill("Record narration",open("Record narration","CC-119"),1).width(Fill)); }
        }
        P::Action(_, "CC-92") => {
            use creator_contracts::domain::{CameraMode as Mode,CameraCurve as Curve,CameraShape as Shape};
            let m=&v.camera;
            let focus=m.mode==Mode::Focus;
            let mut tabs=w::Row::new();
            for (mode,label) in [(Mode::Focus,"Focus"),(Mode::KenBurns,"Ken Burns"),(Mode::Parallax,"Parallax")] {
                let selected=m.mode==mode;
                // Size each tab from its label. A Fill underline in the unbounded
                // scroll row would push every tab after Focus out of reach.
                let caption = container(text(label).size(13))
                    .padding(iced::Padding::from([6, 9]).bottom(13));
                let underline = container(Space::new(Fill, if selected { 3 } else { 1 }))
                    .style(move |t: &Theme| container::Style {
                        background: Some(if selected { t.palette().primary }
                            else { t.palette().text.scale_alpha(0.18) }.into()),
                        border: Border::default().rounded(2),
                        ..Default::default()
                    });
                tabs=tabs.push(button(stack![caption, column![vertical_space(), underline]])
                    .padding(0).style(move|t:&Theme,status|{
                    let mut face=button::text(t,status);
                    face.text_color=if selected {t.palette().primary}
                        else if status==button::Status::Hovered {t.palette().text}else{t.palette().text.scale_alpha(0.7)};
                    face
                }).on_press(M::CameraTab(mode)));
            }
            let tabs=scrollable(tabs).direction(w::scrollable::Direction::Horizontal(
                w::scrollable::Scrollbar::default().width(3).scroller_width(3))).height(42);
            let card=|icon:&'static str,label:&'static str,selected:bool,msg:M|{
                button(column![glyph(icon).width(32).height(32).style(move|t:&Theme,_|svg::Style{
                    color:Some(if selected{t.palette().primary}else{t.palette().text})}),
                    text(label).size(12).width(Fill).align_x(Center)].spacing(4).align_x(Center))
                    .padding([8,2]).width(Fill).style(move|t:&Theme,status|{
                        let tile=style(t,1,status);
                        button::Style{border:tile.border.rounded(9).width(1.).color(if selected{t.palette().primary}
                            else{t.palette().text.scale_alpha(0.12)}),..tile}
                    }).on_press(msg)
            };
            let mut choices=row![card("Camera straight","Linear",m.curve==Curve::Linear,M::CameraCurve(Curve::Linear)),
                card("Camera ease","Bézier",m.curve==Curve::Smooth,M::CameraCurve(Curve::Smooth))].spacing(6);
            if !focus {
                choices=choices.push(card("Camera spline","Spline",m.curve==Curve::Spline,M::CameraCurve(Curve::Spline)));
            }
            list=list.spacing(12).push(title("Motion")).push(choices)
                .push(hint(match m.curve {
                    Curve::Linear=>"Linear · Constant speed",
                    Curve::Smooth=>"Smooth Bézier · Ease in and out",
                    Curve::Spline=>"Spatial spline · Use 3 or more points for a curve",
                }))
                .push(hint(if !v.aiming{"Choose a motion to place or adjust points."}
                    else if focus{"Click to aim. Drag the outline or its handles to resize from the center."}else{"Click to add anchors. Drag to adjust. Delete removes the last point. Esc ends drawing."}))
                ;
            if m.mode!=Mode::Parallax {
                list=list.push(hint(format!("Zoom limit · {}%",m.zoom)))
                    .push(w::slider(100u16..=800,m.zoom,|x|M::CameraEdit("zoom",x)));
                let ticks=m.pause_ticks.unwrap_or(0);
                let ms=v.pause_ms;
                let scale=if ms {48.}else{48000.};
                let input=v.pause_input.as_ref().map(|(s,_)|s.clone())
                    .unwrap_or_else(||(ticks as f64/scale).to_string());
                let limit=v.pause_max.max(ticks).max(480000) as f64/48.;
                list=list.push(hint(if focus {"Pause at target"}else{"Pause at each target"}))
                    .push(row![text_input("0",&input).on_input(M::CameraPause).padding(8).width(Fill),
                        pill("s",M::CameraEdit("pause_ms",0),if ms{1}else{2}).width(34),
                        pill("ms",M::CameraEdit("pause_ms",1),if ms{2}else{1}).width(44),
                        pill("Reset",M::CameraPause("0".into()),1)].spacing(4).align_y(Center))
                    .push(w::slider(0.0..=limit,ticks as f64/48.,move |value|
                        M::CameraPause((if ms {value}else{value/1000.}).to_string())).step(1.0));
                if v.pause_input.as_ref().is_some_and(|(_,valid)| !valid) {
                    list=list.push(hint("Use a non-negative number, e.g. 1.5 s or 500 ms."));
                }else if focus {
                    list=list.push(hint(if let Some((a,b,_))=v.range {
                        let budget=b-a;
                        if ticks>=budget {
                            "Shorten the pause or give Focus more time to zoom and return.".into()
                        } else {
                            let ramps=(budget-ticks).min(38400) as f64/96000.;
                            if ticks>0 {
                                format!("{ramps:.3} s in · {:.3} s hold · {ramps:.3} s out",ticks as f64/48000.)
                            } else {
                                "Focus zooms in and returns within the highlight.".into()
                            }
                        }
                    }else if let Some(t)=m.pause_ticks {
                        format!("0.4 s in · {:.3} s hold · 0.4 s out",t as f64/48000.)
                    }else{"0 uses the highlighted time.".into()}));
                }
            }
            if !focus{
                if m.mode==Mode::KenBurns {
                    let fit=v.range.is_some();
                    let speed=m.scan_speed.unwrap_or(100);
                    let input=v.scan_input.clone().unwrap_or_else(||speed.to_string());
                    if !fit {
                        list=list.push(hint("Camera speed (%)"))
                            .push(row![text_input("100",&input).on_input(M::CameraSpeed).padding(8).width(Fill),
                                pill("Reset",M::CameraEdit("scan",100),1)].spacing(8).align_y(Center))
                            .push(w::slider(1u16..=1200,speed,|x|M::CameraEdit("scan",x)));
                    }
                    if !fit && (!input.bytes().all(|x|x.is_ascii_digit()) || input.parse::<u16>().ok()!=Some(speed)) {
                        list=list.push(hint("Enter a whole number from 1 to 1200."));
                    }else if let Some(plan)=&v.scan_plan {
                        if let Some((a,b,_))=v.range {
                            let hold=m.pause_ticks.unwrap_or(0)*plan.anchors.len() as i64;
                            list=list.push(hint(if hold >= b-a {
                                "Shorten the pauses or give Ken Burns more time to move between anchors.".into()
                            } else {
                                format!("All {} anchors in {:.2} s",plan.anchors.len(),(b-a) as f64/48000.)
                            }));
                        } else {
                            list=list.push(hint(format!("Full scan · {:.2} s · {} anchors",plan.seconds,m.points.len())));
                            if let Some((a,b,_))=interval && (plan.seconds*48000.).ceil() as i64>b-a {
                                let end=a.saturating_add((plan.seconds*48000.).ceil() as i64);
                                list=list.push(hint(format!("Extend the clip to {} and shift later clips if needed.",time(end))));
                            }
                        }
                    }else if m.points.len()>=2 {
                        list=list.push(hint("Increase Zoom limit or move the anchors farther apart."));
                    }
                }else{
                    list=list.push(hint(format!("Pan speed · {}%  ·  {} anchors",m.speed,m.points.len())))
                        .push(w::slider(25u16..=300,m.speed,|x|M::CameraEdit("speed",x)));
                }
                list=list.push(row![pill("Undo point",M::CameraEdit("undo",0),1).width(Fill),
                        pill(if v.aiming{"Finish path"}else{"Edit path"},if v.aiming{M::CameraEdit("finish",0)}else{M::CameraCurve(m.curve)},1).width(Fill)].spacing(6));
            }else{
                list=list.push(title("Highlight")).push(row![
                    card("Camera circle","Circle",m.shape==Shape::Circle,M::CameraShape(Shape::Circle)),
                    card("Camera square","Square",m.shape==Shape::Square,M::CameraShape(Shape::Square)),
                    card("Camera rectangle","Rectangle",m.shape==Shape::Rectangle,M::CameraShape(Shape::Rectangle))
                ].spacing(6));
                if m.shape!=Shape::None{
                    list=list.push(pill("No highlight",M::CameraShape(Shape::None),1).width(Fill))
                        .push(hint(format!("{} · {:.1}%",if m.shape==Shape::Rectangle{"Width"}else{"Size"},m.size[0] as f32/100.)))
                        .push(w::slider(100u16..=10000,m.size[0],|x|M::CameraEdit("width",x)));
                    if m.shape==Shape::Rectangle{
                        list=list.push(hint(format!("Height · {:.1}%",m.size[1] as f32/100.)))
                            .push(w::slider(100u16..=10000,m.size[1],|x|M::CameraEdit("height",x)));
                    }
                    let picker=|name:&'static str,[r,g,b]:[u8;3],keys:[&'static str;3]|{
                        let mut picker=column![row![container(Space::new(24,18)).style(move|_|face(Color::from_rgb8(r,g,b),Color::WHITE,4.,1.)),
                            hint(format!("{name}  #{r:02X}{g:02X}{b:02X}"))].spacing(8)].spacing(5);
                        for ((label,ch),key) in [("R",r),("G",g),("B",b)].into_iter().zip(keys) {
                            picker=picker.push(row![text(label).size(12).width(16),
                                w::slider(0u16..=255,u16::from(ch),move|x|M::CameraEdit(key,x))].align_y(Center));
                        }
                        picker
                    };
                    list=list.push(picker("Outline",m.ink,["red","green","blue"]))
                        .push(checkbox("Glow",m.glow).on_toggle(|b|M::CameraEdit("glow",b as u16)))
                        .push(checkbox("Fade in / out",m.fade).on_toggle(|b|M::CameraEdit("fade",b as u16)))
                        .push(checkbox("Vignette",m.vignette).on_toggle(|b|M::CameraEdit("vignette",b as u16)));
                    if m.vignette{
                        list=list.push(picker("Vignette",m.tint,["vr","vg","vb"]))
                            .push(hint(format!("Opacity · {}%",m.opacity)))
                            .push(w::slider(0u16..=100,m.opacity,|x|M::CameraEdit("opacity",x)))
                            .push(hint(format!("Outside blur · {}",m.blur)))
                            .push(w::slider(0u16..=32,m.blur,|x|M::CameraEdit("blur",x)));
                    }
                }
            }
            if m.mode==Mode::Parallax{
                if m.points.is_empty(){list=list.push(hint("Default pan · left to right"));}
                list=list.push(title("Depth layers"))
                    .push(hint("Use + Track → Parallax. Click a layer name for the whole row or drag across a section. Layer 1 is closest."))
                    .push(row![
                        pill("2D layers",M::CameraEdit("perspective",0),if !m.perspective{2}else{1}).width(Fill),
                        pill("3D camera",M::CameraEdit("perspective",1),if m.perspective{2}else{1}).width(Fill)
                    ].spacing(6))
                    .push(hint(format!("Edge coverage · {}%",m.overscan)))
                    .push(w::slider(100u16..=130,m.overscan,|x|M::CameraEdit("cover",x)));
                if m.perspective {
                    list=list.push(hint(format!("Camera pan · {} px at 1080p",m.travel)))
                        .push(w::slider(0u16..=400,m.travel,|x|M::CameraEdit("travel",x)))
                        .push(hint(format!("Camera push · {}%",m.zoom)))
                        .push(w::slider(100u16..=150,m.zoom,|x|M::CameraEdit("zoom",x)));
                }
                let i=v.depth_slot;
                let [travel,scale,blur]=m.depth[i];
                let layer=e.session.layouts_v1.parallax.values()
                    .find_map(|rows|rows.iter().rev().position(|t|*t==v.range_track));
                list=list.push(text(layer.map_or_else(||"Select a layer".into(),|i|format!("Layer {}",i+1))).size(14));
                if m.perspective {
                    list=list.push(hint(format!("Depth Z · {}  ·  Higher is farther",m.distance[i])))
                        .push(w::slider(0u16..=5000,m.distance[i],move|x|M::Depth(i,3,x)).step(10u16));
                }else{
                    list=list.push(hint(format!("Travel · {travel} px at 1080p")))
                        .push(w::slider(0u16..=400,travel,move|x|M::Depth(i,0,x)))
                        .push(hint(format!("Push · {scale}%")))
                        .push(w::slider(100u16..=150,scale,move|x|M::Depth(i,1,x)));
                }
                list=list.push(hint(format!("Blur · {blur}")))
                    .push(w::slider(0u16..=32,blur,move|x|M::Depth(i,2,x)))
                    .push(title("Finish · selected layer"))
                    .push(hint(format!("Warmth · {:+}",m.warmth)))
                    .push(w::slider(0u16..=40,(m.warmth+20) as u16,|x|M::CameraEdit("warmth",x)))
                    .push(hint(format!("Grain · {}",m.grain)))
                    .push(w::slider(0u16..=20,m.grain,|x|M::CameraEdit("grain",x)));
            }
            if !m.points.is_empty(){ list=list.push(pill("Clear points",M::CameraEdit("clear",0),1).width(Fill)); }
            for p in pieces.iter().filter(|p|Some(p.id)==v.piece || interval.is_some_and(|(a,b,_)|p.start<b && p.start+p.len>a)){
                let id=p.id;
                if e.session.focus.contains_key(&id){
                    list=list.push(pill("Remove old focus",M::CameraSaved(id,usize::MAX,true),1).width(Fill));
                }
                if let Some(moves)=e.session.layouts_v1.camera.get(&id){
                    for (index,path) in moves.iter().enumerate(){
                        let at=p.start+((path.start-p.offset).max(0) as i128*p.len as i128/p.source_len.unwrap_or(p.len) as i128) as i64;
                        let name=match path.mode{Mode::Focus=>"Focus",Mode::KenBurns=>"Ken Burns",Mode::Parallax=>"Parallax"};
                        list=list.push(hint(format!("{name} · #{} · {}",id,time(at))))
                            .push(row![pill("Edit",M::CameraSaved(id,index,false),1).width(Fill),
                                pill("Remove",M::CameraSaved(id,index,true),1).width(Fill)].spacing(6));
                    }
                }
            }
            let apply=match m.mode{Mode::Focus=>"Apply focus",Mode::KenBurns=>"Apply Ken Burns",Mode::Parallax=>"Apply parallax"};
            return container(column![top,tabs,scroll_area(list.padding(iced::Padding::ZERO.right(8))).height(Fill),
                pill(apply,M::CameraEdit("apply",0),2).width(Fill)].spacing(12))
                .padding(13).width(width).height(Fill).style(panel).into()
        }
        P::Action(name, id) => {
            list = list
                .push(title(name))
                .push(hint(format!("{id}  ·  In development")))
                .push(hint("This tool cannot change media in the current build."))
                .push(pill("Back", M::Back, 1));
        }
        P::Hidden => (),
    }
    if let Some(id)=v.piece && e.session.splices.iter().flat_map(|s|s.iter()).any(|p|p.id==id && p.lanes==4) {
        if e.session.poses.get(&id).is_some_and(|p|p.card.is_some()){
            list=list.push(pill("Edit graphic children",open("My graphics","CC-99"),1).width(Fill));
        }
        list=list.push(title("Selected overlay"))
            .push(hint("Drag to move, resize from a corner or press Esc to cancel."))
            .push(row![pill("Position",M::Show(P::Action("Position","CC-96")),1),
                pill("Animate",M::Show(P::Action("Animate","CC-97")),1)].spacing(5))
            .push(row![pill("Duplicate",M::Precision(creator_contracts::domain::TrimKind::Duplicate,None),1),
                pill("Delete",M::DeleteRange,1),pill("More",M::Show(P::Action("Position","CC-96")),1)].spacing(5));
    }
    container(
        column![
            top,
            scroll_area(list.padding(iced::Padding::new(0.).right(7))).height(Fill)
        ]
        .spacing(14),
    )
    .padding(13)
    .width(width)
    .height(Fill)
    .style(panel)
    .into()
}

#[derive(Clone)]
struct Tracks(
    i64, // Actual output duration. Field 7 is the independently adjustable ruler.
    Option<std::sync::Arc<super::performance::View>>,
    creator_analysis::Live,
    // CC-52.02 / .05. The live cursor and playback range in 48 kHz ticks.
    (i64, i64, i64),
    Option<std::sync::Arc<Vec<creator_contracts::domain::Splice>>>,
    Option<(i64, i64, u8)>,
    Option<u64>,
    i64,
    std::sync::Arc<Vec<super::session::Asset>>,
    std::sync::Arc<std::collections::BTreeMap<[u8; 32], creator_analysis::Live>>,
    // Scroll extent, fractional offset, audio paste target, first visible row.
    (u32, f32, u32, usize),
    bool,
    Vec<(u64,String,&'static str)>,
    Option<u64>,
    bool,
    // Frozen independently of the audio paste target.
    u32,
    u64, Option<std::time::Instant>, bool,
    // CC-44. Borrow the last presented image during a ruler drag, without a second seek.
    Option<(w::image::Handle, i64)>,
    Option<[u8; 32]>,
    bool, // CC-81. Snap preference.
    bool, // CC-81. Explicit range mode.
    bool, // Pending transaction.
    Vec<creator_contracts::domain::Transition>,
    std::sync::Arc<std::collections::BTreeSet<u128>>, bool,
    std::sync::Arc<std::collections::BTreeMap<u64,Vec<usize>>>,
    std::sync::Arc<std::collections::BTreeMap<[u8;32],usize>>,
    std::sync::Arc<Vec<([u8;32],u64,bool)>>,
    u8,
    std::sync::Arc<creator_contracts::domain::LayoutBook>,
    std::sync::Arc<std::collections::BTreeSet<u64>>,
    f32, // Fraction of the time axis occupied by the project, excluding the still trim gutter.
);
// CC-81. Lock the selected handle at press, even if the pointer crosses the other edge.
#[derive(Clone, Copy)]
enum RangeDrag {
    Move,
    Start,
    End,
}

// CC-49. The timeline is independent of the cursor and of editor controls.
// Keep the immutable snapshots alive so allocator reuse cannot match stale data.
#[derive(Default)]
struct TrackCache {
    // Temporary viewport while carrying a clip. The authored clock and
    // Time dilation setting never change while the pointer is down.
    pan: Option<(std::time::Instant, std::time::Instant, i8)>,
    scroll_ticks: i64,
    painted_scroll: std::cell::Cell<i64>,
    // Resolve the scope once at press, shared by snapping, painting and drop.
    companions: std::collections::BTreeSet<u64>,
    min_start: i64,
    // Graphics row and the first follower's original start.
    ripple: Option<(u32, i64)>,
    layer_drag:Option<(u32,u64)>,
    last_press: Option<(u64,std::time::Instant)>,
    // CC-81. The second press must land on the same occurrence and row.
    last_piece: Option<(u64, u64, u64, Point, std::time::Instant)>,
    lift_source: Option<u64>,
    dragging: bool,
    shift: bool,
    bypass: bool,
    // The press reuses the exact still handle hit tested by mouse_interaction.
    still_hit: std::cell::Cell<Option<(u64,bool,i64,i64,i64,Option<(u32,i64)>)>>,
    still_bounds: Option<(i64,i64)>,
    edge: Option<(bool,i64)>,
    guide: Option<i64>,
    range_revision: u64,
    range_drag: Option<RangeDrag>,
    previous_range: Option<(i64,i64,u8,u32)>,
    // Lock Shift gestures to the scope at press, even if Shift is released first.
    anchor: Option<(i64, u8, u32)>,
    // Occurrence, original tick under the handle, preview tick.
    moving: Option<(u64, i64, i64)>,
    // CC-81. Press instant, lane, role and media revision. Labels can be renamed.
    hold: Option<(std::time::Instant, u8, &'static str, u64)>,
    lifted: std::cell::Cell<Option<(u64, u8)>>,
    press_x: f32,
    geometry: canvas::Cache,
    overlays: canvas::Cache,
    last_move: std::cell::Cell<Option<(u64, i64, i64)>>,
    last: std::cell::RefCell<Option<(Tracks, bool, Color, u8)>>,
}
/// CC-49 / CC-53. Draw empty, labelled lanes without fabricating a sequence.
impl canvas::Program<M> for Tracks {
    type State = TrackCache;

    // CC-52.01 / CC-58.04. Use the same hit test for the hand, hover
    // treatment and button press, even over a clip. Shift reserves range selection.
    fn mouse_interaction(&self, cache: &TrackCache, bounds: Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        cache.still_hit.set(None);
        if cache.dragging && cache.edge.is_some() {
            return mouse::Interaction::ResizingHorizontally;
        }
        if cache.moving.is_some() && cache.hold.is_some_and(|(at, _, _, rev)|
            rev == self.16 && self.17 == Some(at)) {
            return mouse::Interaction::Grabbing;
        }
        if cache.dragging && let Some(drag) = cache.range_drag {
            return match drag {
                RangeDrag::Move => mouse::Interaction::Grabbing,
                RangeDrag::Start | RangeDrag::End => mouse::Interaction::ResizingHorizontally,
            };
        }
        if cache.dragging && cache.anchor.is_none() && cache.moving.is_none() {
            return mouse::Interaction::Grabbing;
        }
        // Yellow handles sit above the playhead and clip trims, only on painted rows.
        if cache.layer_drag.is_some(){return mouse::Interaction::Grabbing;}
        if let Some(p)=cursor.position_in(bounds) && p.x<(bounds.width*0.09).clamp(86.,114.) && p.y>=32. {
            let line=((bounds.height-32.)/self.12.len().clamp(1,6) as f32).max(1.);
            if let Some((id,_,_))=self.12.get(((p.y-32.)/line+self.10.1) as usize)
                && self.31.parallax.values().any(|rows|rows.contains(&(id.saturating_sub(2) as u32))) {
                if self.31.parallax.values().any(|rows|rows.last()==Some(&(id.saturating_sub(2) as u32)))
                    && (p.x-81.).abs()<=10. && (((p.y-32.)/line+self.10.1).fract()<0.5) {
                    return mouse::Interaction::Pointer;
                }
                return mouse::Interaction::Grab;
            }
        }
        if !cache.dragging && !cache.shift && let Some((from, to, mask)) = self.5
            && 0 <= from && from < to && to <= self.7
            && let Some(p) = cursor.position_in(bounds) && p.y >= 32.
        {
            let line = ((bounds.height - 32.) / self.12.len().clamp(1, 6) as f32).max(1.);
            let index = ((p.y - 32.) / line + self.10.1) as usize;
            if let Some((id, _, role)) = self.12.get(index) {
                let lane = match *role { "Graphics" => 4, "Video" => 1, _ => 2 };
                if mask == 7 || mask & lane != 0 && id.saturating_sub(2) == u64::from(self.15) {
                    let left = (bounds.width * 0.09).clamp(86., 114.);
                    let width = (bounds.width - left - 14.).max(1.) * self.33;
                    let x = |tick: i64| left + width * (tick as f64 / self.7 as f64) as f32;
                    if (p.x - x(from)).abs().min((p.x - x(to)).abs()) <= 6. {
                        return mouse::Interaction::ResizingHorizontally;
                    }
                }
            }
        }
        // Still trims are available in both pointer and range modes. Shift
        // draws through a handle. Keep the ruler free for playhead scrubbing.
        if !cache.dragging && !cache.shift && !self.23 && self.7>0
            && let Some(p)=cursor.position_in(bounds) && p.y>=32.
            && let Some(cuts)=&self.4 {
            let line=((bounds.height-32.)/self.12.len().clamp(1,6) as f32).max(1.);
            let left=(bounds.width*0.09).clamp(86.,114.);
            let width=(bounds.width-left-14.).max(1.)*self.33;
            if p.x>=left-5. && let Some((row,_, "Graphics"))=self.12.get(((p.y-32.)/line+self.10.1) as usize)
                && let Some(slots)=self.27.get(row) {
                let x=|t:i64|left+width*(t as f64/self.7 as f64) as f32;
                // CC-30 guarantees time order within a lane. Only inspect
                // occurrences touching the pointer's twelve-pixel hit zone.
                let first=slots.partition_point(|&i|x(cuts[i].start+cuts[i].len)<p.x-6.);
                let hit=slots[first..].iter().enumerate().map(|(i,&slot)|(first+i,&cuts[slot]))
                    .take_while(|(_,q)|x(q.start)<=p.x+6.).filter_map(|(i,q)|{
                    let (l,r)=(x(q.start),x(q.start+q.len));
                    let head=p.x<(l+r)*0.5;
                    let distance=(p.x-if head {l}else{r}).abs();
                    // Keep a usable body on short clips. At a shared edge
                    // prefer the side under the pointer, then the picked clip.
                    let inside=p.x>=l && p.x<r;
                    if distance>6. || inside && distance>(0.33*(r-l)).max(1.)
                        || self.25.contains(&u128::from(q.id))
                        || self.32.len()>1 && self.32.contains(&q.id)
                        || !creator_probe::is_still(&self.8.get(*self.28.get(&q.source)?)?.format) {return None}
                    // The painted seam belongs to the outgoing image. Move
                    // just inside the next image for its leading handle.
                    Some(((head || distance>0.5,!inside,Some(q.id)!=self.6,distance.to_bits()),
                          (q.id,head,if head{q.start}else{q.start+q.len},i)))
                }).min_by_key(|h|h.0);
                if let Some((_,(id,head,origin,i)))=hit {
                    let clip=&cuts[slots[i]];
                    let (min,max)=if head {
                        (i.checked_sub(1).map_or(0,|j|{let prev=&cuts[slots[j]];prev.start+prev.len}),clip.start+clip.len-1)
                    }else{ (clip.start+1, i64::MAX/4) };
                    let ripple = slots.get(i+1).filter(|_| !head)
                        .map(|&j| (clip.track.unwrap_or_default(),cuts[j].start));
                    cache.still_hit.set(Some((id,head,origin,min,max.max(min),ripple)));
                    return mouse::Interaction::ResizingHorizontally;
                }
            }
        }
        // The ruler and the cyan line remain grabbable in range selection mode.
        // Hold Shift to select through the line. Keep yellow edge handles above it.
        if !cache.dragging && !cache.shift && self.7 > 0
            && let Some(p) = cursor.position_in(bounds)
        {
            let left = (bounds.width * 0.09).clamp(86., 114.);
            let width = (bounds.width - left - 14.).max(1.) * self.33;
            let at = left + width * (self.3.0 as f64 / self.7 as f64).clamp(0., 1.) as f32;
            if p.y >= 10. && (p.x>=left || p.y<32.) && (p.x - at.round()).abs() <= if p.y < 32. { 16. } else { 11. } {
                return mouse::Interaction::Grab;
            }
        }
        if !cache.dragging && (cache.shift || self.22) && cursor.position_in(bounds)
            .is_some_and(|p| p.y >= 32. && p.x >= (bounds.width * 0.09).clamp(86.,114.)) {
            return mouse::Interaction::Crosshair;
        }
        mouse::Interaction::default()
    }

    // CC-40.02 / CC-52.01. Hit-test against the same inset and clock as draw.
    fn update(
        &self,
        cache: &mut TrackCache,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<M>) {
        use canvas::event::Status::{Captured, Ignored};
        use mouse::Event::*;
        if let canvas::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(keys)) = &event {
            cache.shift = keys.shift();
            cache.bypass = keys.alt();
        }
        if cache.dragging && (cache.anchor.is_some() || cache.moving.is_some()) && matches!(event, canvas::Event::Keyboard(
            iced::keyboard::Event::KeyPressed {key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape), ..})) {
            cache.dragging = false;
            cache.pan = None;
            cache.moving = None;
            cache.last_piece = None;
            cache.lift_source = None;
            cache.hold = None;
            cache.edge = None;
            cache.guide = None;
            if cache.anchor.take().is_some() {
                if cache.range_revision != self.16 { return (Captured, None); }
                let (a,b,m,t) = cache.previous_range.take().unwrap_or((0,0,7,0));
                return (Captured, Some(M::SetSelection(a,b,m,t)));
            }
            return (Captured, Some(M::EndPieceDrag));
        }
        let canvas::Event::Mouse(event) = event else {
            return (Ignored, None);
        };
        let left = (bounds.width * 0.09).clamp(86., 114.);
        let width = (bounds.width - left - 14.).max(1.) * self.33;
        let (scroll_max, fraction, _, _) = self.10;
        let line = ((bounds.height - 32.) / self.12.len().clamp(1, 6) as f32).max(1.);
        let lane = |y: f32| {
            if y < 32. { return (0,0); }
            self.12.get(((y-32.)/line + fraction) as usize).map_or((0,0), |(id,_,role)| {
                let mask = match *role { "Graphics" => 4, "Video" => 1, _ => 2 };
                (mask, id.saturating_sub(2) as u32)
            })
        };
        let time = |x: f32| {
            ((self.7 as f64 * f64::from(((x - left) / width).clamp(0., 1.))).round() as i64)
                .clamp(0, self.7)
        };
        // CC-81. Compare in timeline ticks using a six-logical-pixel
        // tolerance. Break equal-distance ties by time, independent of row order.
        let snap = |tick: i64, exclude: Option<(u64,&std::collections::BTreeSet<u64>)>, bypass: bool| {
            if !self.21 || bypass { return None; }
            let tolerance = (6. * self.7 as f64 / f64::from(width)).ceil() as u64;
            self.4.iter().flat_map(|v| v.iter()).filter(|p| exclude.is_none_or(|(id,group)|
                p.id != id && !group.contains(&p.id)))
                .flat_map(|p| [p.start, p.start + p.len]).chain([0, self.3.0, self.7])
                .filter(|t| t.abs_diff(tick) <= tolerance)
                .min_by_key(|t| (t.abs_diff(tick), *t))
        };
        let adjust_range = |cache: &mut TrackCache, x: f32, grab: i64| {
            let (a,b,m,t)=cache.previous_range?;
            let dx = x - cache.press_x;
            if let Some(edge @ (RangeDrag::Start | RangeDrag::End)) = cache.range_drag {
                // Preserve the grab offset and the opposite endpoint to the exact tick.
                let start = matches!(edge, RangeDrag::Start);
                let (origin, min, max) = if start { (a, 0, b - 1) } else { (b, a + 1, self.7) };
                let delta = (f64::from(dx) * self.7 as f64 / f64::from(width)).round() as i64;
                let raw = origin.saturating_add(delta).clamp(min, max);
                cache.guide = if delta == 0 { None } else {
                    snap(raw, None, cache.bypass).filter(|v| (min..=max).contains(v))
                };
                let dest = cache.guide.unwrap_or(raw);
                // Avoid dispatching unchanged selections on click, snap or release.
                if dest == grab { return None; }
                if let Some(anchor) = &mut cache.anchor { anchor.0 = dest; }
                let (from, to) = if start { (dest, b) } else { (a, dest) };
                return Some(M::SetSelection(from, to, m, t));
            }
            let at = if dx.abs() < 3. { grab } else { time(x) };
            let len=b-a;
            let raw=(a+(at-grab)).clamp(0,self.7-len);
            cache.guide=snap(raw,None,cache.bypass).filter(|v|*v<=self.7-len);
            let mut dest=cache.guide.unwrap_or(raw);
            if cache.guide.is_none() && let Some(tail)=snap(raw+len,None,cache.bypass).filter(|v|*v>=len) {
                cache.guide=Some(tail);
                dest=tail-len;
            }
            if at==grab {dest=a;cache.guide=None;}
            Some(M::SetSelection(dest,dest+len,m,t))
        };
        let x = match event {
            WheelScrolled { delta } if scroll_max > 0 && cursor.is_over(bounds) && !cache.dragging => {
                // Apply each event relatively. Multiple wheel messages can
                // arrive before the next view is built. Respect pixel deltas.
                let (rows, precise) = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => (-y, false),
                    mouse::ScrollDelta::Pixels { y, .. } => (-y / line, true),
                };
                return (Captured, (rows != 0.).then_some(M::ScrollTracks(rows, precise)));
            }
            ButtonPressed(mouse::Button::Right) => {
                cache.last_piece = None;
                let Some(p) = cursor.position_in(bounds) else {
                    return (Ignored, None);
                };
                let (row, track) = lane(p.y);
                if row == 0 || cache.dragging {
                    return (Ignored, None);
                }
                let at = if p.x < left { self.3.0 } else { time(p.x) };
                if row != 2 || !self.11 || p.x < left {
                    return (Captured, Some(M::Layer(row, track, at)));
                }
                if let Some(list) = &self.4 {
                    if let Some(clip) = list.iter().find(|q| {
                        q.lanes & 2 != 0
                            && q.track.unwrap_or_default() == track
                            && at >= q.start
                            && at < q.start + q.len
                    }) {
                        return (Captured, Some(M::ClipLevel(clip.id, clip.gain.unwrap_or(100))));
                    }
                } else if track == 0 && self.0 > 0 && at < self.0 {
                    return (Captured, Some(M::ClipLevel(1, 100)));
                }
                return (Captured, Some(M::Layer(row, track, at)));
            }
            ButtonPressed(mouse::Button::Left) => {
                cache.dragging = false;
                cache.scroll_ticks = 0;
                cache.pan = None;
                cache.companions.clear();
                cache.min_start = 0;
                cache.ripple = None;
                cache.anchor = None;
                cache.range_drag = None;
                cache.moving = None;
                cache.hold = None;
                cache.lift_source = None;
                cache.edge = None;
                cache.guide = None;
                let previous = cache.last_piece.take();
                let Some(p) = cursor.position_in(bounds) else {
                    return (Ignored, None);
                };
                let hand = self.mouse_interaction(cache, bounds, cursor);
                cache.still_bounds=None;
                if let Some((id,head,origin,min,max,ripple))=cache.still_hit.get() {
                    cache.still_bounds=Some((min,max));
                    cache.ripple = ripple;
                    let pressed=std::time::Instant::now();
                    cache.dragging=true;
                    cache.press_x=p.x;
                    cache.edge=Some((head,origin));
                    cache.moving=Some((id,origin,origin));
                    cache.hold=Some((pressed,4,"Graphics",self.16));
                    return (Captured,Some(M::PickPiece(id,time(p.x),Some(pressed),false)));
                }
                if hand == mouse::Interaction::ResizingHorizontally && let Some((a, b, mask)) = self.5 {
                    let middle = left + width * ((a as f64 + b as f64) / (2. * self.7 as f64)) as f32;
                    let (handle, tick) = if p.x < middle { (RangeDrag::Start, a) } else { (RangeDrag::End, b) };
                    cache.range_drag = Some(handle);
                    cache.dragging = true;
                    cache.press_x = p.x;
                    cache.previous_range = Some((a, b, mask, self.15));
                    cache.range_revision = self.16;
                    cache.anchor = Some((tick, mask, self.15));
                    return (Captured, None);
                }
                // Give a second press on the same clip priority over the playhead.
                let second = previous.filter(|&(id, source, rev, point, pressed)| {
                    !cache.shift && self.16 == rev && self.6 == Some(id)
                        && pressed.elapsed().as_millis() < 440 && point.distance(p) <= 5.
                        && p.y >= 32. && p.x >= left
                        && self.12.get(((p.y - 32.) / line + fraction) as usize)
                            .is_some_and(|r| r.0 == source)
                        && self.4.iter().flat_map(|v| v.iter()).any(|q| {
                            q.id == id && time(p.x) >= q.start && time(p.x) < q.start + q.len
                        })
                });
                if (p.x >= left || p.y < 32.) && second.is_none() && hand == mouse::Interaction::Grab {
                    cache.dragging = true;
                    // Preserve the pointer's offset so picking up the edge
                    // of the target does not jump the preview by several frames.
                    cache.press_x = p.x - left - width * (self.3.0 as f64 / self.7 as f64).clamp(0., 1.) as f32;
                    return (Captured, Some(M::PointerScrub(self.3.0)));
                }
                cache.press_x = 0.;
                let (row, track) = lane(p.y);
                if p.x < left && row != 0 && self.14 {
                    let index = ((p.y - 32.) / line + fraction) as usize;
                    let (id, name, _) = &self.12[index];
                    if (p.x-81.).abs()<=10. && (((p.y-32.)/line+fraction).fract()<0.5)
                        && let Some((&group,_))=self.31.parallax.iter().find(|(_,rows)|rows.last()==Some(&track)) {
                        cache.last_press=None;
                        return (Captured,Some(M::AddDepth(group)))
                    }
                    cache.layer_drag=self.31.parallax.values().any(|rows|rows.contains(&track)).then_some((track,self.16));
                    let double = cache.last_press.take().is_some_and(|(last, time)| {
                        last == *id && time.elapsed().as_millis() < 440 && self.13 == Some(*id)
                    });
                    if !double {
                        cache.last_press = Some((*id, std::time::Instant::now()));
                    }
                    let rect = Rectangle {
                        x: bounds.x,
                        y: bounds.y + 32. + line * (index as f32 + 0.5 - fraction) - 13.,
                        width: left - 2.,
                        height: 26.,
                    };
                    return (
                        Captured,
                        Some(M::PickLayer(*id, name.clone(), double.then_some(rect))),
                    );
                }
                cache.last_press = None;
                if p.x < left - 5. || self.7 == 0 {
                    return (Captured, Some(M::Show(P::Chooser)));
                }
                let at = time(p.x);
                // 7 is a selection mask for every row, including offscreen audio.
                // Only individual media lane masks are stored in the project.
                if p.x >= left || row != 0 || cache.shift {
                    cache.dragging = true;
                    let row = if row == 0 { 7 } else { row };
                    if row != 7 && !cache.shift && !self.23
                        && let Some(piece) = self.4.iter().flat_map(|v| v.iter()).find(|q| {
                            q.lanes & row != 0
                                && q.track.unwrap_or_default() == track
                                && at >= q.start
                                && at < q.start + q.len
                        }) && (!self.22 || second.is_some() || self.32.contains(&piece.id))
                    {
                        cache.press_x = p.x;
                        cache.moving = Some((piece.id, piece.start, piece.start));
                        let pressed = std::time::Instant::now();
                        let (source, _, role) = self.12[((p.y - 32.) / line + fraction) as usize];
                        let grouped = self.32.len()>1 && self.32.contains(&piece.id);
                        if second.is_some_and(|s| s.0 == piece.id) {
                            cache.lift_source = Some(source);
                        } else if !grouped {
                            cache.last_piece = Some((piece.id, source, self.16, p, pressed));
                            // Preserve a body target on very short occurrences.
                            let hit = (12. * self.7 as f64 / f64::from(width)).ceil() as i64;
                            let hit = hit.min(piece.len / 3);
                            // Still handles have already been resolved above.
                            let still = row == 4 && self.28.get(&piece.source).and_then(|&i| self.8.get(i))
                                .is_some_and(|a| creator_probe::is_still(&a.format));
                            if !still && at - piece.start <= hit {
                                cache.edge = Some((true, piece.start));
                            } else if !still && piece.start + piece.len - at <= hit {
                                cache.edge = Some((false, piece.start + piece.len));
                                cache.moving = Some((piece.id, piece.start + piece.len, piece.start + piece.len));
                            }
                        }
                        if cache.edge.is_none() && cache.lift_source.is_none() {
                            let cuts = self.4.as_deref().unwrap();
                            if grouped {
                                cache.companions.clone_from(&self.32);
                            } else {
                                cache.companions.extend(cuts.iter().filter(|q| q.lanes & row != 0
                                    && q.track.unwrap_or_default() == track).map(|q| q.id));
                            }
                            for q in cuts {
                                if let Some(sound) = q.paired_audio
                                    && (cache.companions.contains(&q.id) || cache.companions.contains(&sound)) {
                                    cache.companions.extend([q.id, sound]);
                                }
                            }
                            if let Some(first) = cuts.iter().find(|q| cache.companions.contains(&q.id)) {
                                cache.min_start = piece.start - first.start;
                            }
                        }
                        cache.hold = Some((pressed, row, role, self.16));
                        return (Captured, Some(M::PickPiece(piece.id, at, Some(pressed), cache.lift_source.is_some())));
                    }
                    cache.press_x = p.x;
                    cache.previous_range = self.5.map(|(a,b,m)| (a,b,m,self.15));
                    cache.range_revision = self.16;
                    // CC-81. Move the existing selection from the exact grab
                    // point. Shift always draws a replacement. Pointer-mode
                    // clip and trim hits and playhead capture have priority.
                    if !cache.shift && let Some((l,r,m,t))=cache.previous_range
                        && (l..r).contains(&at) && (m==7 || (row==m && track==t))
                        && r<=self.7 {
                        cache.range_drag = Some(RangeDrag::Move);
                        cache.anchor=Some((at,m,t));
                    } else {
                        cache.anchor = Some((snap(at,None,cache.bypass).unwrap_or(at), row, track));
                    }
                    return (Captured, None);
                }
                // CC-52.01. Only a grab on the playhead arms a scrub.
                return (Captured, None);
            }
            CursorMoved { position } if cache.dragging => {
                if let Some((id, origin, _)) = cache.moving {
                    let px = position.x - bounds.x;
                    let dx = px - cache.press_x;
                    // Keep the scale fixed while carrying a clip. A deeper,
                    // longer edge hold accelerates travel, then stops as soon
                    // as the pointer returns to the interior of the ruler.
                    let free = cache.edge.is_none()
                        || cache.still_bounds.is_some() && matches!(cache.edge,Some((false,_)));
                    let active = dx.abs() >= 4. || cache.scroll_ticks > 0;
                    let right = bounds.width - 14.;
                    let pressure = if free && active && bounds.contains(position) {
                        if px > right - 28. { ((px - right + 28.) / 28.).min(1.) }
                        else if px < left + 28. && cache.scroll_ticks > 0 {
                            -((left + 28. - px) / 28.).min(1.)
                        } else { 0. }
                    } else { 0. };
                    let prior = cache.pan.take();
                    if pressure != 0. && cache.hold.is_some_and(|(t,_,_,rev)| self.17==Some(t) && self.16==rev) {
                        let now = std::time::Instant::now();
                        let dir = pressure.signum() as i8;
                        let (began,last,_) = prior.filter(|p|p.2==dir).unwrap_or((now,now,dir));
                        let elapsed = now.duration_since(began).as_secs_f64();
                        let dt = now.duration_since(last).as_secs_f64().min(0.05);
                        let speed = (self.7 as f64 / 96_000.).clamp(1.,30.)
                            * (1. + (elapsed-0.4).max(0.)).powi(3);
                        let step = (dt * speed.min(600.) * 48_000. * f64::from(pressure).powi(3)).round() as i64;
                        cache.scroll_ticks = (cache.scroll_ticks + step).clamp(0,i64::MAX/4-self.7.min(i64::MAX/4));
                        if dir>0 || cache.scroll_ticks>0 { cache.pan = Some((began,now,dir)); }
                    }
                    let delta = if active {
                        (f64::from(px.clamp(left,right.max(left))-cache.press_x)
                            * self.7 as f64 / f64::from(width)).round() as i64
                    } else { 0 };
                    let dest = origin.saturating_add(delta).saturating_add(cache.scroll_ticks);
                    if cache.last_piece.is_some_and(|s| s.3.distance(position - iced::Vector::new(bounds.x, bounds.y)) > 5.) {
                        cache.last_piece = None;
                    }
                    let mut dest = dest.clamp(0,if free {i64::MAX/4} else {self.7});
                    cache.guide = None;
                    if active {
                        let exclude = Some((id,&cache.companions));
                        cache.guide = snap(dest,exclude,cache.bypass);
                        if let Some(t) = cache.guide { dest = t; }
                        else if cache.edge.is_none()
                            && let Some(piece) = self.4.iter().flat_map(|v| v.iter()).find(|p| p.id == id)
                            && let Some(t) = snap(dest+piece.len,exclude,cache.bypass).filter(|t| *t >= piece.len) {
                            dest = t-piece.len;
                            cache.guide = Some(t);
                        }
                    }
                    if let Some((min,max))=cache.still_bounds {
                        dest=dest.clamp(min,max);
                        cache.guide=cache.guide.filter(|&tick|tick==dest);
                    } else if dest < cache.min_start {
                        dest = cache.min_start;
                        cache.guide = None;
                    }
                    cache.moving = Some((id, origin, dest));
                    return (Captured, None);
                }
                if let Some((from, row, track)) = cache.anchor {
                    if self.16 != cache.range_revision { cache.dragging = false; cache.anchor = None; return (Captured,None); }
                    if cache.range_drag.is_some() {
                        return (Captured, adjust_range(cache, position.x - bounds.x, from));
                    }
                    if (position.x - bounds.x - cache.press_x).abs() < 3. { return (Captured,None); }
                    let at = time(position.x - bounds.x);
                    cache.guide = snap(at,None,cache.bypass);
                    let at = cache.guide.unwrap_or(at);
                    return (
                        Captured,
                        Some(M::SetSelection(
                            from.min(at),
                            from.max(at),
                            row,
                            track,
                        )),
                    );
                }
                position.x - bounds.x - cache.press_x
            }
            ButtonReleased(mouse::Button::Left) | CursorLeft if cache.layer_drag.is_some()=>{
                let (from,rev)=cache.layer_drag.take().unwrap();
                if rev==self.16 && let Some(p)=cursor.position_in(bounds) {
                    let (mask,to)=lane(p.y);
                    if mask==4 && to!=from {return (Captured,Some(M::OrderDepth(from,to)))}
                }
                return (Captured,None)
            }
            ButtonReleased(mouse::Button::Left) | CursorLeft if cache.dragging => {
                cache.dragging = false;
                cache.pan = None;
                cache.guide = None;
                let edge = cache.edge.take();
                let movement = cache.moving.take();
                let anchor = cache.anchor.take();
                let hold = cache.hold.take();
                let lifted = cache.lift_source.take().is_some();
                if movement.is_none() && anchor.is_none() && !matches!(event, CursorLeft) {
                    return (Captured, Some(M::ReleaseScrub));
                }
                if matches!(event, CursorLeft) || cursor.position_in(bounds).is_none() {
                    cache.last_piece = None;
                    if movement.is_some() { return (Captured, Some(M::EndPieceDrag)); }
                    return (Captured, anchor.filter(|_| cache.range_revision == self.16).map(|_| {
                        let (a,b,m,t) = cache.previous_range.take().unwrap_or((0,0,7,0));
                        M::SetSelection(a,b,m,t)
                    }));
                }
                if let Some((id, _, at)) = movement {
                    let Some((pressed, lane, role, revision)) = hold else { return (Captured, Some(M::EndPieceDrag)); };
                    let p = cursor.position_in(bounds).unwrap();
                    if revision != self.16 { return (Captured,Some(M::EndPieceDrag)); }
                    // Only an explicit lift can change rows. Ordinary drags
                    // stay on the source row even if the mouse drifts vertically.
                    let destination = if lifted {
                        if p.y < 32. || p.x < left { return (Captured,Some(M::EndPieceDrag)); }
                        let index = ((p.y - 32.) / line + fraction) as usize;
                        let Some(&(dest, _, kind)) = self.12.get(index) else { return (Captured,Some(M::EndPieceDrag)); };
                        if kind != role { return (Captured,Some(M::EndPieceDrag)); }
                        super::PieceDrop::Lift(lane,dest)
                    } else { super::PieceDrop::Together(std::mem::take(&mut cache.companions)) };
                    if !lifted && cache.scroll_ticks == 0 && (p.x-cache.press_x).abs() < 4. {
                        return (Captured,Some(M::TimelineClick(None)));
                    }
                    if let Some((head,origin)) = edge {
                        use creator_contracts::domain::TrimKind;
                        return (Captured,Some(M::Precision(if head { TrimKind::Head } else { TrimKind::Tail },
                            Some((at-origin,id,revision)))));
                    }
                    return (Captured, Some(M::DropPiece(pressed,id,at,revision,destination)));
                }
                if let Some((from, row, track)) = anchor {
                    if cache.range_revision != self.16 { return (Captured,None); }
                    if cache.range_drag.is_some() && !(matches!(cache.range_drag,Some(RangeDrag::Move))
                        && row!=7 && cursor.position_in(bounds).is_some_and(|p|(p.x-cache.press_x).abs()<3.)) {
                        let Some(p)=cursor.position_in(bounds) else {return (Captured,None)};
                        let result = adjust_range(cache, p.x, from);
                        cache.guide=None;
                        return (Captured,result);
                    }
                    if cursor.position_in(bounds).is_some_and(|p| (p.x-cache.press_x).abs() < 3.) {
                        // A click still selects the occurrence. Wait for
                        // release so dragging over it never begins a move.
                        let at = time(cache.press_x);
                        // Wait for release so a drag still highlights time on
                        // the ruler. An empty-space click sets the paste point.
                        if !cache.shift && row==7 && self.7>self.0 && at>=self.0 {
                            return (Captured,Some(M::PointerScrub(at)));
                        }
                        let hit = self.4.iter().flat_map(|cuts| cuts.iter()).find(|q|
                            row != 7 && q.lanes & row != 0 && q.track.unwrap_or_default() == track
                            && at >= q.start && at < q.start + q.len
                        ).map(|q| q.id);
                        if cache.shift && let Some(id)=hit {return (Captured,Some(M::TogglePiece(id)))}
                        if let Some(id) = hit && let Some(p) = cursor.position_in(bounds)
                            && let Some(&(source,_,_)) = self.12.get(((p.y-32.)/line+fraction) as usize) {
                            cache.last_piece=Some((id,source,self.16,p,std::time::Instant::now()));
                        }
                        return (Captured,Some(M::TimelineClick(hit)));
                    }
                    if let Some(p) = cursor.position_in(bounds) {
                        let at = snap(time(p.x),None,cache.bypass).unwrap_or_else(||time(p.x));
                        if at != from {
                            return (Captured, Some(M::SetSelection(from.min(at), from.max(at), row, track)));
                        }
                        return (Captured, Some(M::SetSelection(from, from, row, track)));
                    }
                }
                return (Captured, None);
            }
            _ => return (Ignored, None),
        };
        let duration = self.7;
        let (position, lo, end) = self.3;
        let hi = if end == 0 { duration } else { end };
        if hi <= lo {
            return (Captured, None);
        }
        let ratio = f64::from(((x - left) / width).clamp(0., 1.));
        // Select the last visible frame at the right edge, never the exclusive end.
        let raw = ((duration as f64 * ratio) as i64).min(hi - 1);
        let tick = (raw / 800 * 800).max(lo);
        (
            Captured,
            (tick != position).then_some(M::PointerScrub(tick)),
        )
    }

    fn draw(
        &self,
        cache: &TrackCache,
        r: &Renderer,
        theme: &Theme,
        b: Rectangle,
        pointer: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use std::sync::Arc;
        let dark = mono(theme);
        let ink = theme.palette().text;
        let movement = cache.moving.filter(|_| cache.hold.is_some_and(|(t,_,_,rev)| self.17 == Some(t) && self.16 == rev));
        let lift = movement.and_then(|(id, _, at)| {
            let (pressed, lane, role, _) = cache.hold?;
            cache.lift_source?;
            let progress = pressed.elapsed().as_secs_f32() / 0.15;
            (progress >= 0.).then_some((id, lane, role, at, if self.18 { 1. } else { progress.min(1.) }))
        });
        let lifted = lift.map(|(id, lane, ..)| (id, lane));
        let lift_changed = cache.lifted.replace(lifted) != lifted;
        let scroll = if movement.is_some() {cache.scroll_ticks} else {0};
        let scroll_changed = cache.painted_scroll.replace(scroll) != scroll;
        let moving_changed = cache.last_move.get() != movement.filter(|_| lift.is_none());
        let group_delta = movement.filter(|_| !cache.companions.is_empty())
            .map_or(0, |(_, origin, at)| at - origin);
        let ripple = movement.and_then(|(_,_,at)| {
            let (false,end) = cache.edge? else {return None};
            let (row,next) = cache.ripple?;
            let shift = if end == next { at-end } else { (at-next).max(0) };
            Some((row,next,shift))
        });
        let placement = |p: &creator_contracts::domain::Splice| {
            if group_delta != 0 && cache.companions.contains(&p.id) {
                p.start + group_delta
            } else if let Some((row,next,shift)) = ripple
                && p.lanes == 4 && p.track.unwrap_or_default() == row && p.start >= next {
                p.start + shift
            } else { p.start }
        };
        let mut last = cache.last.borrow_mut();
        let language=LOCALE.load(std::sync::atomic::Ordering::Relaxed);
        let unchanged = last.as_ref().is_some_and(|(old, matte, text, lang)| {
            *lang==language &&
            *matte == dark
                && *text == ink
                && self.20 == old.20 && Arc::ptr_eq(&self.25, &old.25) && self.26 == old.26
                && self.0 == old.0
                && self.7 == old.7 && self.33 == old.33
                && self.10 == old.10 && self.12 == old.12 && self.13 == old.13 && Arc::ptr_eq(&self.31,&old.31)
                && (self.4.as_ref().map(Arc::as_ptr) == old.4.as_ref().map(Arc::as_ptr)
                    || (self.4.as_ref().is_some_and(|p| p.len() == 1) && self.4 == old.4))
                && Arc::ptr_eq(&self.29,&old.29) && self.30==old.30
                && Arc::ptr_eq(&self.9, &old.9)
                && Arc::ptr_eq(&self.8, &old.8)
                && self.1.as_ref().map(Arc::as_ptr) == old.1.as_ref().map(Arc::as_ptr)
                && self.2.motion.as_ref().map(Arc::as_ptr) == old.2.motion.as_ref().map(Arc::as_ptr)
                && self.2.peaks.as_ref().map(Arc::as_ptr) == old.2.peaks.as_ref().map(Arc::as_ptr)
        });
        if !unchanged || last.as_ref().is_none_or(|(old, _, _, _)| {
            self.24 != old.24 || old.6 != self.6 || !Arc::ptr_eq(&self.32,&old.32) || (old.3.1, old.3.2) != (self.3.1, self.3.2)
        }) || lift_changed || moving_changed || scroll_changed {
            cache.last_move.set(movement.filter(|_| lift.is_none()));
            cache.overlays.clear();
            *last = Some((self.clone(), dark, ink, language));
        }
        if !unchanged || lift_changed || scroll_changed || moving_changed && cache.edge.is_none() {
            cache.geometry.clear();
        }
        // Iced invalidates the cached geometry automatically when the canvas resizes.
        let left = (b.width * 0.09).clamp(86., 114.);
        let available = (b.width - left - 14.).max(1.) * self.33;
        let target = self.10.2;
        let line = ((b.height - 32.) / self.12.len().clamp(1, 6) as f32).max(1.);
        let top = |index: usize| 32. + (index as f32 - self.10.1) * line;
        // A single random starting hue per session. Step by the golden angle
        // in absolute row order so neighboring rows contrast even across pages.
        static START_HUE: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| {
            f64::from(getrandom::u32().unwrap_or(0)) / 4_294_967_296.
        });
        let row_color = |row: usize| {
            let hue = (*START_HUE + (self.10.3 + row) as f64 * 0.38196601125).fract() as f32 * 6.;
            let channel = |n: f32| 0.47 + 0.51 * (((hue + n) % 6. - 3.).abs() - 1.).clamp(0., 1.);
            Color::from_rgb(channel(0.), channel(4.), channel(2.))
        };
        let row_for = |lane:u8,track:u32| {
            let id=if track != 0 { 2+u64::from(track) } else { match lane {4=>0,2=>2,_=>1} };
            self.12.iter().position(|r|r.0==id)
        };
        // CC-47. Pending edits have their own order. Never use a committed
        // row index on them. Linked tracks may expose the same piece twice.
        let visible = || {
            let list = self.4.as_deref().map_or(&[][..], |v|v.as_slice());
            let indexed = !self.23 && !self.27.is_empty() && self.14;
            let rows = self.12.iter().flat_map(|r|self.27.get(&r.0).into_iter().flatten().copied());
            let mut slots = if indexed {rows.collect::<Vec<_>>()} else { (0..list.len()).collect() };
            slots.sort_unstable();
            slots.dedup();
            slots.into_iter().filter_map(|i|list.get(i))
        };
        let asset = |source| self.28.get(&source).and_then(|&i|self.8.get(i))
            .filter(|a|a.source_id.or_else(||a.identity.map(|id|id.0))==Some(source))
            .or_else(||self.8.iter().find(|a|a.source_id.or_else(||a.identity.map(|id|id.0))==Some(source)));
        let lanes = cache.geometry.draw(r, b.size(), |f| {
            if let Some(index)=self.12.iter().position(|r|Some(r.0)==self.13) {
                let y = top(index).max(32.);
                let height = (top(index+1).min(b.height) - y).max(0.);
                let accent=tone(theme,row_color(index));
                f.fill_rectangle(Point::new(0.,y),Size::new(b.width,height),accent.scale_alpha(0.16));
                f.fill_rectangle(Point::new(0.,y),Size::new(3.,height),accent);
            }
            let label = |f: &mut canvas::Frame, s: String, x: f32, y: f32, c: Color| {
                f.fill_text(canvas::Text {
                    shaping: if s.is_ascii() { Default::default() } else { Shaping::Advanced },
                    content: s,
                    position: Point::new(x, y),
                    color: tone(theme, c),
                    // CC-48.05. Canvas labels do not inherit the renderer's font.
                    font: if y == 6. {iced::Font::MONOSPACE} else {super::UI_FONT},
                    size: 12.5.into(),
                    ..Default::default()
                });
            };
            for (index,(id,name,role)) in self.12.iter().enumerate() {
                let c = row_color(index);
                let y = top(index) + line * 0.5 - 8.;
                if y < 32. || y + 15. > b.height { continue; }
                let lock = if self.26 && !matches!(*role, "Graphics" | "Video") { "Locked " } else { "" };
                let title = if name.strip_prefix(*role).is_some_and(|n| n.trim().chars().all(|c| c.is_ascii_digit())) {
                    translate(name.as_str())
                } else { std::borrow::Cow::Borrowed(name.as_str()) };
                let track=id.saturating_sub(2) as u32;
                let slot=self.31.parallax.values().find_map(|rows|rows.iter().position(|t|*t==track));
                let first=slot.is_some() && self.31.parallax.values().any(|rows|rows.last()==Some(&track));
                if first {
                    let size=(line*0.44).min(12.5);
                    let cy=y+8.-(line*0.25).min(8.);
                    // Eight monospace cells, then five logical pixels to the plus.
                    f.fill_text(canvas::Text {content:"Parallax".into(),position:Point::new(72.-4.8*size,cy),
                        vertical_alignment:iced::alignment::Vertical::Center,
                        font:iced::Font::MONOSPACE,size:size.into(),color:tone(theme,CYAN),..Default::default()});
                    f.fill_rectangle(Point::new(77.,cy-1.),Size::new(9.,2.),tone(theme,CYAN));
                    f.fill_rectangle(Point::new(80.5,cy-4.5),Size::new(2.,9.),tone(theme,CYAN));
                    if line<34. {
                        f.fill_text(canvas::Text {content:short(&title,12),position:Point::new(23.,y+8.+line*0.25),
                            vertical_alignment:iced::alignment::Vertical::Center,
                            size:size.into(),color:tone(theme,c),..Default::default()});
                        continue;
                    }
                }
                let row_y = if first { y + 8. } else { y };
                let mid = row_y + 8.;
                let ink = tone(theme, c);
                let mut x = 12.;
                // Draw the tree and track indicators once in the cached lane geometry.
                // A text face may contain both elbows but lack the middle branch.
                if Some(*id) == self.13 {
                    let check = canvas::Path::new(|path| {
                        path.move_to(Point::new(x, mid));
                        path.line_to(Point::new(x + 3., mid + 3.));
                        path.line_to(Point::new(x + 9., mid - 4.));
                    });
                    f.stroke(&check, canvas::Stroke::default().with_width(1.5).with_color(ink));
                    x += 12.;
                } else if *id == 2 + u64::from(target) && self.4.is_some() {
                    f.fill(&canvas::Path::circle(Point::new(x + 3., mid), 2.), ink);
                    x += 9.;
                }
                let title = if let Some(depth) = slot {
                    let start = if first { mid } else { mid - 6. };
                    let end = if depth == 0 { mid } else { mid + 6. };
                    f.fill_rectangle(Point::new(x + 2., start), Size::new(1., end - start), ink);
                    f.fill_rectangle(Point::new(x + 2., mid), Size::new(6., 1.), ink);
                    x += 11.;
                    title
                } else if lock.is_empty() {
                    title
                } else {
                    format!("{}{title}", translate(lock)).into()
                };
                label(f, short(&title, ((left - x - 3.) / 7.5) as usize), x, row_y, c);
            }
            let ruler_ms=(self.7.max(0) as u64).div_ceil(48);
            let steps = ((available / 112.).floor().max(1.) as usize)
                .min(if ruler_ms==0 {usize::MAX} else {(ruler_ms/1000).max(1) as usize});
            for i in 0..=steps {
                let x = left + available * i as f32 / steps as f32;
                if i == 0 || ruler_ms>0 {
                    let t = scroll as u64 / 48 + (ruler_ms as u128 * i as u128 / steps as u128) as u64;
                    let stamp = if (1..1000).contains(&ruler_ms) {
                        format!("{t} ms")
                    } else {
                        clock(t)
                    };
                    let label_width = stamp.chars().count() as f32 * 8.6;
                    label(f, stamp, x.min(b.width - label_width - 2.), 6., SUB);
                }
            }
            // CC-44. Snap the edges once. Subpixel changes in the software
            // canvas clip can otherwise erase narrow peaks at large offsets.
            let mut bar = |x: f32, y: f32, width: f32, height: f32, c: Color| {
                let c = if theme.palette().primary == RED {
                    if c == LINE || c == iced::color!(0x163348) {
                        RED_EDGE
                    } else if c == iced::color!(0x0d394a) {
                        Color::BLACK
                    } else if c == CYAN || c == iced::color!(0xffc96b) {
                        tone(theme, c)
                    } else {
                        RED
                    }
                } else if mono(theme) {
                    if c == LINE || c == iced::color!(0x163348) {
                        EDGE
                    } else if c == iced::color!(0x0d394a) {
                        Color::BLACK
                    } else if c == CYAN || c == iced::color!(0xffc96b) {
                        Color::WHITE
                    } else {
                        iced::color!(0x999999)
                    }
                } else {
                    c
                };
                let (right, bottom) = ((x + width).round(), (y + height).round());
                let (x, y) = (x.round(), y.round());
                f.fill_rectangle(
                    Point::new(x, y),
                    Size::new((right - x).max(1.), (bottom - y).max(1.)),
                    c,
                )
            };
            for i in 0..self.12.len() {
                bar(0., top(i).max(32.), b.width, 1., iced::color!(0x163348));
            }
            for i in 0..=steps * 10 {
                let x = left + available * i as f32 / (steps * 10) as f32;
                bar(
                    x,
                    if i % 10 == 0 { 23. } else { 27. },
                    1.,
                    if i % 10 == 0 { 9. } else { 5. },
                    LINE,
                );
            }
            let mut bar = |x: f32, y: f32, width: f32, height: f32, color| {
                let bottom = (y + height).min(b.height);
                let y = y.max(32.);
                let right = (x + width).min(b.width - 14.);
                let x = x.max(left);
                if bottom > y && right > x { bar(x, y, right-x, bottom - y, color); }
            };
            // The cached layer is independent of playhead ticks. Reduce each
            // visible source interval to at most one maximum per screen pixel.
            if self.4.is_some() {
                let scale = available as f64 / self.7.max(1) as f64;
                for piece in visible() {
                    let relative = placement(piece) - scroll;
                    if relative + piece.len <= 0 || relative as f64 * scale >= f64::from(b.width-left) {
                        continue;
                    }
                    let Some(a) = asset(piece.source)
                    else {
                        continue;
                    };
                    // CC-142. Draw approved markers from immutable review
                    // data even before the analysis cache has warmed up.
                    if piece.lanes&1!=0 && let Some((id,_))=a.identity
                        && let Some(row)=row_for(1,piece.track.unwrap_or_default()) {
                        let ticks=|us:u64|((i128::from(us)*48+500)/1000) as i64;
                        let span=piece.source_len.unwrap_or(piece.len).max(1);
                        let lo=self.29.partition_point(|s| (s.0,ticks(s.1))<(id,piece.offset));
                        for &(key,us,ok) in &self.29[lo..] {
                            let delta=ticks(us)-piece.offset;
                            if key!=id || delta>=span {break;}
                            if ok {
                                let t=relative as f64+delta as f64*piece.len as f64/span as f64;
                                bar(left+(t*scale) as f32,top(row)+2.,2.,line-4.,iced::color!(0x55f6ac));
                            }
                        }
                    }
                    let Some(data) = a.identity.and_then(|id| {
                        self.9.get(&id.0).or_else(|| (self.20 == Some(id.0)).then_some(&self.2))
                    }) else {
                        continue;
                    };
                    let total = a.duration_ms.max(1) as f64 * 48.;
                    let x = left + (relative as f64 * scale) as f32 + 3.;
                    let width = (piece.len as f64 * scale) as f32 - 5.;
                    if width < 1. {
                        continue;
                    }
                    for (mask, series) in [(1, data.motion.as_deref()), (2, data.peaks.as_deref())] {
                        let Some(series) = series.filter(|v| !v.is_empty()) else {
                            continue;
                        };
                        let track = piece.track.unwrap_or_default();
                        if piece.lanes & mask == 0 || lifted == Some((piece.id, mask)) { continue; }
                        let Some(row) = row_for(mask,track) else {continue;};
                        let base = top(row + 1) - 6.;
                        let room = (line - if line >= 35. && width > 56. { 26. } else { 12. }).max(1.);
                        let n = series.len();
                        let bins = piece.source_len.unwrap_or(piece.len) as f64 * n as f64 / total;
                        let offset = piece.offset as f64 * n as f64 / total;
                        let count = width.ceil().min(bins.ceil() as f32).max(1.) as usize;
                        let stride = width / count as f32;
                        if mask == 2 {
                            bar(x, base - room * 0.5, width, 1., iced::color!(0xd4987e));
                        }
                        for i in 0..count {
                            let lo = (offset + bins * i as f64 / count as f64).floor() as usize;
                            let hi = (offset + bins * (i + 1) as f64 / count as f64).ceil() as usize;
                            let value = series[lo.min(n)..hi.min(n)].iter().copied().fold(0f32, f32::max);
                            if value <= 0. {
                                continue;
                            }
                            let at = x + i as f32 * stride;
                            if mask == 1 {
                                let height = (value.sqrt() * room).max(2.).min(room);
                                let sample = available / (ruler_ms as f32 * 0.004).max(1.);
                                bar(
                                    at,
                                    base - height,
                                    (stride.max(sample) * 0.85).min(x + width - at).max(1.),
                                    height,
                                    CYAN,
                                );
                            } else {
                                let peak =
                                    (value * piece.gain.unwrap_or(100) as f32 / 100.).min(1.).sqrt() * room;
                                if peak > 0. {
                                    bar(
                                        at,
                                        base - (room + peak) * 0.5,
                                        (stride * 0.8).max(1.),
                                        peak.max(1.),
                                        iced::color!(0xffbe94),
                                    );
                                }
                            }
                        }
                    }
                }
                return;
            }
            // CC-44 / CC-119 / CC-142. All lanes are drawn from the same
            // time-domain bins. These are read-only summaries, never fake edits.
            {
                if self.0<=0 {return}
                let available=available*(self.0 as f64/self.7.max(1) as f64) as f32;
                let report = self.1.as_ref().map(|v| &v.output.report);
                let video = report.and_then(|r| r.video.as_ref());
                let audio = report.and_then(|r| r.audio.as_ref());
                let w = available / creator_analysis::BINS as f32;
                if let Some(motion) = video.map(|v| v.motion.as_slice()).or(self.2.motion.as_deref()) {
                    let top = 32. + line * 1.15;
                    bar(left, top, available, line * 0.70, iced::color!(0x0d394a));
                    for (i, &diff) in motion.iter().enumerate().filter(|(_, v)| **v > 0.) {
                        let hh = (diff.sqrt() * line * 0.62).max(2.);
                        let step = available / (self.0 as f32 / 12000.).max(1.);
                        let width = (step * 0.86).max(w).min(available - i as f32 * w);
                        bar(
                            left + i as f32 * w,
                            top + line * 0.67 - hh,
                            width.max(1.),
                            hh,
                            iced::color!(0x26b7c3),
                        );
                    }
                    let duration=self.0 as f64*1000./48.;
                    for &(us,threshold) in video.map(|v|v.shots.as_slice()).unwrap_or_default() {
                        if threshold>self.30 {continue;}
                        bar(
                            left + (us as f64/duration) as f32 * available,
                            top - 3.,
                            2.,
                            line * 0.7 + 6.,
                            iced::color!(0xffc96b),
                        );
                    }
                }
                if let Some(peaks) = audio.map(|a| a.peaks.as_slice()).or(self.2.peaks.as_deref()) {
                    let center = 32. + line * 2.5;
                    bar(left, center - 0.5, available, 1., iced::color!(0x906456));
                    for (i, &peak) in peaks.iter().enumerate() {
                        let y = peak.clamp(0., 1.).sqrt() * line * 0.42;
                        if y > 0. {
                            bar(
                                left + i as f32 * w,
                                center - y,
                                (w * 0.77).max(1.),
                                y * 2.,
                                iced::color!(0xf2a688),
                            );
                        }
                    }
                }
            }
        });
        // CC-40.05 / CC-52.02, .05. Update only the playhead and selection
        // marks. Keep expensive waveform geometry cached across clock ticks.
        let (position, start, end) = self.3;
        let duration = self.7.max(1) as f64;
        let x = |ticks: i64| left + available * ((ticks-scroll) as f64 / duration).clamp(0., 1./f64::from(self.33)) as f32;
        let overlays = cache.overlays.draw(r, b.size(), |cursor| {
            if (start > 0 || end > 0 && end < self.0) && (end==0 && self.0>scroll || end>scroll) {
                let from = x(start);
                let to = x(if end == 0 {self.0} else {end});
                let color = tone(theme, iced::color!(0xffc96b));
                cursor.fill_rectangle(Point::new(from, 29.), Size::new((to - from).max(1.), 3.), color);
                for edge in [from, to] {
                    cursor.fill_rectangle(Point::new(edge.round(), 23.), Size::new(2., 12.), color);
                }
            }
            for t in &self.24 {
                for (a,b,c) in [(t.start,t.cut,iced::color!(0x087bff)),(t.cut,t.end,iced::color!(0xffa3ca))] {
                    if b <= scroll {continue;}
                    cursor.fill_rectangle(Point::new(x(a),32.),Size::new((x(b)-x(a)).max(1.),3.),
                        tone(theme,c).scale_alpha(if t.bypass {0.35}else{1.}));
                }
            }
            for piece in visible() {
                let base = placement(piece);
                let selected = self.6 == Some(piece.id) || self.32.contains(&piece.id) || base != piece.start;
                let drag = movement.filter(|m| lift.is_none() && m.0 == piece.id);
                let (start,end) = match (drag,cache.edge) {
                    (Some((_,_,at)),Some((true,_))) => (at.min(piece.start+piece.len-1),piece.start+piece.len),
                    (Some((_,_,at)),Some((false,_))) => (piece.start,at.max(piece.start+1)),
                    (Some((_,_,at)),None) => (at,at+piece.len),
                    _ => (base,base+piece.len)
                };
                if end <= scroll || x(start) >= b.width - 14. { continue; }
                let width = (x(end) - x(start) - 1.).max(1.);
                let mut caption = format!("#{}", piece.id);
                if width > 104.
                    && let Some(source) = asset(piece.source)
                {
                    caption.push_str("   ");
                    caption.push_str(&short(&source.name(), ((width - 48.) / 8.).min(48.) as usize));
                }
                for lane in [1, 2, 4] {
                    if piece.lanes & lane == 0 || lifted == Some((piece.id, lane)) {
                        continue;
                    }
                    let track = piece.track.unwrap_or_default();
                    let Some(row) = row_for(lane,track) else {continue;};
                    let y = (top(row) + 3.).max(32.);
                    let h = (top(row+1) - 3.).min(b.height) - y;
                    if h <= 0. { continue; }
                    let color = tone(theme, row_color(row));
                    cursor.fill_rectangle(
                        Point::new(x(start), y),
                        Size::new(width, h),
                        color.scale_alpha(if selected { 0.53 } else { 0.24 }),
                    );
                    if top(row) + 3. >= 32. {
                        cursor.fill_rectangle(Point::new(x(start), y), Size::new(width, h.min(2.)), color);
                    }
                    cursor.fill_rectangle(Point::new(x(start), y), Size::new(2., h), color);
                    if width > 56. && h >= 29. && top(row) + 3. >= 32. {
                        cursor.fill_text(canvas::Text {
                            content: if self.25.contains(&u128::from(piece.id)) || lane == 2 && self.26 {
                                format!("Locked · #{}", piece.id)
                            } else if lane == 2 && (piece.gain == Some(0) || piece.mix.is_some_and(|m|m.muted)) {
                                format!("Muted · #{}", piece.id)
                            } else if lane == 2 && piece.mix.is_some_and(|m|m.solo) {
                                format!("Solo · #{} · {}%", piece.id, piece.gain.unwrap_or(100))
                            } else if lane == 2 && piece.gain.is_some() {
                                format!("#{}   {}%", piece.id, piece.gain.unwrap_or(100))
                            } else {
                                caption.clone()
                            },
                            position: Point::new(x(start) + 6., y + 3.),
                            size: 11.into(),
                            font: super::UI_FONT,
                            shaping: if caption.is_ascii() { Shaping::Basic } else { Shaping::Advanced },
                            color: ink,
                            ..Default::default()
                        });
                    }
                }
            }
        });
        let mut cursor = canvas::Frame::new(r, b.size());
        if let Some(t) = cache.guide.filter(|_| cache.dragging) {
            cursor.fill_rectangle(Point::new(x(t).round(),0.),Size::new(2.,b.height),tone(theme,iced::color!(0xffce50)));
        }
        // Range movement only touches this small foreground pass. Clip
        // captions and waveforms stay cached throughout the drag.
        if let Some((from, to, mask)) = self.5 {
            let shade = tone(theme, iced::color!(0xffdf3d));
            let width = (x(to) - x(from)).max(1.);
            for (index, &(id, _, role)) in self.12.iter().enumerate() {
                let lane = match role { "Graphics" => 4, "Video" => 1, _ => 2 };
                let selected = mask == 7 || mask & lane != 0 && id.saturating_sub(2) == u64::from(self.15);
                if !selected { continue; }
                let y = top(index).max(32.);
                let line = top(index+1).min(b.height) - y;
                if line <= 0. { continue; }
                cursor.fill_rectangle(
                    Point::new(x(from), y),
                    Size::new(width, (line - 1.).max(1.)),
                    if cache.dragging { shade.scale_alpha(0.58) } else { shade.scale_alpha(0.75) },
                );
                // Canvas text is drawn above geometry. Keep a contrasting
                // band in the caption area without measuring text per tick.
                if self.4.is_some() && line >= 35. {
                    cursor.fill_rectangle(
                        Point::new(x(from), y + 4.),
                        Size::new(width, 17.),
                        tone(theme, iced::color!(0x526414)),
                    );
                }
                for edge in [x(from), x(from) + (width - 2.).max(0.)] {
                    cursor.fill_rectangle(Point::new(edge, y), Size::new(width.min(2.), line), shade);
                }
            }
        }
        let at = x(position).round();
        let color = tone(theme, CYAN);
        let hand = self.mouse_interaction(cache, b, pointer);
        if position < scroll {
            // The playhead is outside the viewport while dragging downstream.
        } else if movement.is_none() && matches!(hand, mouse::Interaction::Grab | mouse::Interaction::Grabbing) {
            let active = hand == mouse::Interaction::Grabbing;
            let halo = if active { 14. } else { 10. };
            cursor.fill_rectangle(
                Point::new(at - halo / 2., 26.),
                Size::new(halo, (b.height - 26.).max(0.)),
                color.scale_alpha(if active { 0.33 } else { 0.21 }),
            );
            let highlight = tone(theme, iced::color!(0xaffaff));
            cursor.fill_rectangle(Point::new(at - 1., 26.), Size::new(3., (b.height - 26.).max(0.)), highlight);
            cursor.fill_rectangle(Point::new(at - 8., 19.), Size::new(17., 9.), color);
            cursor.fill_rectangle(Point::new(at - 4., 22.), Size::new(9., 3.), highlight);
        } else {
            cursor.fill_rectangle(Point::new(at, 26.), Size::new(1.5, (b.height - 26.).max(0.)), color);
            cursor.fill_rectangle(Point::new(at - 6., 20.), Size::new(13., 8.), color);
        }
        // Canvas text renders above geometry. Reserve the blank ruler cell
        // over the row names so timestamps cannot overlap the scale.
        if let Some((id,origin,tick)) = movement {
            let value = if let Some((head,_)) = cache.edge
                && let Some(clip) = self.4.iter().flat_map(|v|v.iter()).find(|p|p.id==id && p.lanes==4) {
                let len = if head { clip.len+origin-tick } else { clip.len+tick-origin };
                format!("{:.3} s",len.max(1) as f64/48_000.)
            } else {
                format!("{:02}:{:02}:{:02}.{:03}",tick/172_800_000,tick/2_880_000%60,tick/48_000%60,tick/48%1000)
            };
            let size = ((left-10.)/(0.65*value.len() as f32)).min(12.);
            cursor.fill_rectangle(Point::new(0.,4.),Size::new(left-4.,22.),Color::BLACK.scale_alpha(0.75));
            cursor.fill_text(canvas::Text {
                content:value,position:Point::new(3.,7.),size:size.into(),
                font:iced::Font::MONOSPACE,color:Color::WHITE,..Default::default()
            });
        }
        if cache.dragging && cache.anchor.is_none() && cache.moving.is_none()
            && let Some((image, tick)) = &self.19
            && let w::image::Handle::Rgba { width, height, .. } = image
            && *width != 0 && *height != 0 && b.height >= 98. && available >= 130.
        {
            // Label the frame actually shown. A pending cold seek may be ahead of it.
            let scale = (112. / *width as f32).min(62. / *height as f32);
            let size = Size::new(*width as f32 * scale, *height as f32 * scale);
            let x = (at - 59.).clamp(left, left + available - 118.);
            cursor.fill_rectangle(Point::new(x, 4.), Size::new(118., 86.), Color::BLACK.scale_alpha(0.92));
            cursor.draw_image(Rectangle::new(Point::new(x + (118. - size.width) / 2., 7. + (62. - size.height) / 2.), size), image);
            cursor.fill_text(canvas::Text {
                content: format!("{:02}:{:02}.{:03}", tick / 2_880_000, tick / 48_000 % 60, tick / 48 % 1000),
                position: Point::new(x + 30., 71.), size: 11.into(), color: Color::WHITE,
                font: iced::Font::MONOSPACE, ..Default::default()
            });
        }
        // CC-81. Paint just the lifted segment and eligible rows above
        // the cached timeline. The pointer never changes authored state.
        if let Some((id, lane, role, at, amount)) = lift
            && let Some(piece) = self.4.iter().flat_map(|v| v.iter()).find(|p| p.id == id)
            && let Some(point) = pointer.position_in(b)
        {
            for (index, (row, _, kind)) in self.12.iter().enumerate() {
                if *kind != role || Some(*row) == cache.lift_source { continue; }
                let y = top(index).max(32.);
                let height = top(index + 1).min(b.height) - y - 1.;
                if height <= 0. { continue; }
                let shade = canvas::gradient::Linear::new(Point::new(0., y), Point::new(b.width, y))
                    .add_stop(0., Color::WHITE.scale_alpha(0.10))
                    .add_stop(1., iced::color!(0xcccccc).scale_alpha(0.10));
                cursor.fill_rectangle(Point::new(0., y), Size::new(b.width, height), shade);
            }
            let scale = 1. + 0.10 * amount;
            let opacity = 1. - 0.20 * amount;
            let width = ((available as f64 * piece.len as f64 / duration) as f32 - 1.).max(1.);
            let size = Size::new(width * scale, (line - 6.).max(1.) * scale);
            let x = x(at) - (size.width - width) * 0.5;
            let y = point.y - size.height * 0.5 - 6. * amount;
            let accent = tone(theme, row_for(lane, piece.track.unwrap_or_default()).map(row_color).unwrap_or(CYAN));
            cursor.fill_rectangle(Point::new(x, y + 4.), size, Color::BLACK.scale_alpha(0.25 * amount));
            cursor.fill_rectangle(Point::new(x, y), size, accent.scale_alpha(opacity));
            cursor.fill_rectangle(Point::new(x, y), Size::new(size.width, 2.), ink.scale_alpha(opacity));
            if size.width > 56. && let Some(asset) = self.8.iter().find(|a| a.source_id == Some(piece.source)) {
                cursor.fill_text(canvas::Text {
                    content: format!("#{id}   {}", short(&asset.name(), ((size.width - 48.) / 8.).min(48.) as usize)),
                    position: Point::new(x + 6., y + 3.), size: (11. * scale).into(),
                    font: super::UI_FONT, shaping: Shaping::Advanced, color: Color::BLACK.scale_alpha(opacity), ..Default::default()
                });
            }
        }
        vec![lanes, overlays, cursor.into_geometry()]
    }
}
pub(super) const TIMELINE_TARGETS: [&str; 9] = [
    "range-tool", "move-tool", "snap", "split", "animation", "transitions", "measure", "link", "combine",
];
pub(super) const TIMELINE_STEP: f32 = 34.;

fn timeline(e: &Editor, width: f32, h: f32, can_dock_media: bool) -> El<'_> {
    let msg = M::Show(P::Chooser);
    // Reserve whole rows after the actual notices and job controls are laid
    // out. Center the visible buttons and scroll the overflow independently.
    let rail = w::responsive(move |size| {
        let side = 32.;
        let gap = TIMELINE_STEP - side;
        let visible = ((size.height - 8. + gap) / TIMELINE_STEP).floor()
            .clamp(1., TIMELINE_TARGETS.len() as f32);
        let actions = [
            ("Select range", M::SelectTool(!e.select_range), e.select_range),
            ("Move clip", M::SelectTool(false), !e.select_range),
            ("Snap", M::ToggleSnap, e.snap),
            ("Split", open("Split", "CC-82"), false),
            ("Animation studio", M::Scene(crate::SceneAction::OpenStudio), false),
            ("Transitions", open("Transitions", "CC-89"), e.panel == P::Action("Transitions", "CC-89")),
            ("Measure", M::Show(P::Chooser), false),
            ("Link", M::Precision(creator_contracts::domain::TrimKind::Link, None), false),
            ("Combine", open("Combine", "CC-119"), e.panel == P::Action("Combine", "CC-119")),
        ];
        let mut buttons = w::Column::new().spacing(gap);
        for (target, (name, action, active)) in TIMELINE_TARGETS.into_iter().zip(actions) {
            buttons = buttons.push(locate!(e, target, tool(name, action, active, side)));
        }
        container(scrollable(buttons).id(scrollable::Id::new("timeline-tools"))
            .height(visible * TIMELINE_STEP - gap)
            .direction(scrollable::Direction::Vertical(
                scrollable::Scrollbar::new().width(3).scroller_width(3).spacing(2)))
            .style(|theme, status| {
                // Keep the tool rail's scroll geometry and keyboard reveal offsets.
                let mut style = scrollable::default(theme, status);
                style.vertical_rail.background = None;
                style.vertical_rail.border = Default::default();
                style.vertical_rail.scroller.color = Color::TRANSPARENT;
                style.vertical_rail.scroller.border = Default::default();
                style
            }))
            .center_y(Fill).padding(iced::Padding::new(0.).left(7.).right(2.)).into()
    });

    let sequence = e.viewer.sequence;
    let ticks = e.viewer.duration.unwrap_or_else(|| {
        loaded(e).map_or(0, |a| {
            a.duration_ms.saturating_mul(48).min(i64::MAX as u64) as i64
        })
    });
    // Extend only the editing surface. Synthetic clips, media clocks and
    // the source viewer retain their measured durations.
    let browsing = !sequence && e.session.splices.is_some();
    let ruler=if browsing {ticks}else{ticks.max(e.time_dilation)};
    // Page the grouped rows together. Hit testing and paint use the same IDs.
    let scroll_max = if sequence { e.session.rows.len().saturating_sub(6) as u32 } else { 0 };
    let offset = e.track_scroll.min(scroll_max as f32);
    let first = offset.floor() as usize;
    let fraction = offset.fract();
    let rows: Vec<_> = if sequence {
        e.session.rows.iter().skip(first).take(if fraction > 0. { 7 } else { 6 }).cloned().collect()
    } else {
        vec![(0,"Graphics".into(),"Graphics"),(1,"Video".into(),"Video"),
             (2,if ticks == 0 {"Voice".into()} else {"Audio".into()},"Audio"),(3,"Music".into(),"Music")]
    };
    let editing = e.rename_layer.as_ref().and_then(|(value, _)| {
        let (id, _) = e.selected_layer.as_ref()?;
        let index = rows.iter().position(|r| r.0 == *id)?;
        Some((value.clone(), index, rows.len()))
    });
    // Resolve a visible example without selecting or moving a clip.
    let focus = e.spotlight.as_ref()
        .filter(|s| matches!(s.target, "rename" | "select" | "nudge"))
        .map(|spot| {
            let visible = rows.len().clamp(1, 6);
            let row = |id| rows.iter().take(visible).position(|r| r.0 == id)
                .filter(|&i| i != 0 || fraction == 0.);
            let mut index = e.selected_layer.as_ref().and_then(|s| row(s.0))
                .or_else(|| row(1)).unwrap_or(0);
            let mut clip = None;
            if spot.target != "rename" && sequence && ticks > 0
                && let Some(pieces) = &e.session.splices {
                for piece in pieces.iter() {
                    let id = match piece.track.unwrap_or_default() {
                        0 if piece.lanes & 1 != 0 => 1,
                        0 if piece.lanes & 4 != 0 => 0,
                        n => 2 + u64::from(n),
                    };
                    if let Some(i) = row(id) {
                        index = i;
                        clip = Some((piece.start as f32 / ruler as f32, piece.len as f32 / ruler as f32));
                        if Some(piece.id) == e.viewer.piece || e.viewer.piece.is_none() { break; }
                    }
                }
            }
            (spot.clone(), (index as f32 - fraction, visible as f32, clip))
        });
    let tracks = w::Canvas::new(Tracks(
            ticks,
            if sequence { None } else { e.perf.result.clone() },
            e.perf.live.clone(),
            (e.viewer.edit_cursor.unwrap_or(e.viewer.position), e.viewer.start, e.viewer.end),
            e.pending_cuts.clone().or_else(|| if sequence { e.session.splices.clone() }
                else if e.session.splices.is_none() && ticks > 0 {
                    let a = loaded(e)?;
                    let source = a.source_id.or_else(|| a.identity.map(|v| v.0))?;
                    let lanes = u8::from(a.width > 0) | (u8::from(a.streams.iter().any(|s| s.kind == "audio")) << 1);
                    Some(std::sync::Arc::new(vec![creator_contracts::domain::Splice {
                        id:1, source, lanes, offset:0, start:0, len:ticks, gain: None, mix: None,
                        paired_audio:None, source_len:None, track:None
                    }]))
                } else { None }),
            e.viewer.range,
            e.viewer.piece,
            ruler,
            e.session.items.clone(),
            e.perf.bars.clone(),
            if sequence {
                (scroll_max, fraction, e.audio_target, first)
            } else {
                (0, 0., 0, 0)
            },
            sequence
                || (e.session.splices.is_none()
                    && loaded(e).is_some_and(|a| a.streams.iter().any(|s| s.kind == "audio"))),
            rows,
            e.selected_layer.as_ref().map(|s|s.0),
            sequence || e.session.splices.is_none(),
            e.viewer.range_track,
            e.media_revision, e.piece_press, e.modal.reduced,
            e.viewer.picture.as_ref().filter(|_| !e.viewer.playing && !e.viewer.closed)
                .map(|image| (image.clone(), e.viewer.picture_tick)),
            e.perf.analyzing, e.snap, e.select_range, e.pending_cuts.is_some(),
            if sequence {e.session.transitions.clone()} else {Vec::new()},
            e.session.locked_clips.clone(), e.session.audio_locked,
            e.session.row_index.clone(), e.session.source_index.clone(),
            e.session.shots.clone(),e.perf.sensitivity.unwrap_or(60),e.session.layouts_v1.clone(),e.multi.clone(),
            // Leave room to lengthen the final image. The seek clock and
            // yellow range still stop at the actual end of the project.
            if sequence && ruler==ticks && ticks>0 && e.session.overlay_intervals.last().is_some_and(|&(_,end,_)|end==ticks) {
                0.8
            } else {1.},
        ))
        .width(Fill)
        .height(Fill);
    let area = w::mouse_area(Element::new(MenuKeys {
        dilation_edit: false, motion: false, content: tracks.into(),
        active: false, rename_bounds: None, spotlight: None,
        translation: Some(iced::Vector::ZERO), track: None,
    }))
    .interaction(mouse::Interaction::Pointer);
    let mut area = stack![area];
    if let Some((value, index, count)) = editing {
        area = area.push(w::responsive(move |size| {
            let line = ((size.height - 32.) / count.min(6) as f32).max(1.);
            let top = (32. + line * (index as f32 + 0.5 - fraction) - 13.).clamp(32., (size.height - 26.).max(32.));
            let field = text_input("Layer name", &value)
                .id(w::text_input::Id::new("row-name"))
                .on_input(M::LayerText)
                .on_submit(M::EndRename(true))
                .padding([4, 6])
                .size(13)
                .width((size.width * 0.09).clamp(86., 114.) - 2.);
            container(opaque(field))
                .padding(iced::Padding::new(0.).top(top))
                .into()
        }));
    }
    if let Some((id, gain)) = e.viewer.level {
        let clip = e.session.splices.iter().flat_map(|s|s.iter()).find(|p|p.id == id);
        let length = clip.map_or(ticks, |p|p.len).max(1);
        let mix = e.viewer.level_mix;
        let field = |index:usize| text_input("Samples", &e.viewer.level_fields[index])
            .on_input(move |s| M::ClipTiming(index,s)).size(12).padding(5).width(106);
        let fade = |name: &'static str, index:usize| {
            let count = e.viewer.level_fields[index].trim().parse::<i64>().unwrap_or(0);
            let fraction = (count as f64 / length as f64).clamp(0., 1.) as f32;
            row![
                text(name).size(12).width(54),
                w::slider(0.0..=1.0, fraction, move |x:f32|
                    M::ClipTiming(index, ((x as f64 * length as f64).round() as i64).to_string()))
                    .step((1. / length as f32).max(f32::EPSILON)).width(Fill),
                field(index)
            ].align_y(Center).spacing(6)
        };
        let card = column![
            row![text(format!("Clip #{id} · {gain}%")).size(14),horizontal_space(),
                pill("×", M::DismissLevel, 1).width(30).height(24)].align_y(Center),
            hint(format!("Source offset {} · {} samples at 48 kHz", clip.map_or(0,|p|p.offset),length)),
            row![text("Start sample").size(12),horizontal_space(),field(0)].align_y(Center),
            row![text("Volume").size(12).width(54),
                w::slider(0..=200u16, gain, move |g| M::ClipLevel(id, g)).step(1u16),
                pill("100%", M::ClipLevel(id, 100), 1).height(26)].align_y(Center).spacing(6),
            row![text("Pan").size(12).width(54),
                w::slider(-100i16..=100, mix.pan, M::ClipPan),
                text(format!("{:+}",mix.pan)).size(12).width(36),
                pill("Center", M::ClipPan(0), 1).height(26)].align_y(Center).spacing(6),
            fade("Fade in",1), fade("Fade out",2),
            hint("Fade lengths in samples. Overlapping fades multiply."),
        ].spacing(5).padding(iced::Padding::new(0.).right(10));
        let actions = row![
            pill(if mix.muted {"Unmute"} else {"Mute"}, M::ClipMute, if mix.muted {2} else {1}),
            pill(if mix.solo {"Unsolo"} else {"Solo"}, M::ClipSolo, if mix.solo {2} else {1}),
            horizontal_space(), pill("Apply", M::ApplyLevel, 2)
        ].spacing(6);
        let controls = column![scroll_area(card).height(Fill), actions].spacing(6);
        area = area.push(
            container(opaque(container(controls).padding(10).width(374)
                .height((h - 66.).clamp(110., 310.)).style(quiet)))
                .align_right(Fill)
                .align_bottom(Fill),
        );
    }
    let area: El = if let Some((spot, track)) = focus {
        Element::new(MenuKeys { dilation_edit: false, motion: false,
            content: area.into(), active: false, rename_bounds: None,
            spotlight: Some(spot), translation: Some(iced::Vector::ZERO), track: Some(track),
        })
    } else { area.into() };
    // CC-49 / CC-53 / CC-54. Keep the timeline stable while a job changes
    // state. Show its controls here without reserving a permanent footer.
    use creator_contracts::{TaskContext, domain::{JobHandle, JobProgress, Revision}};
    use std::sync::atomic::Ordering::Acquire;
    let progress = e.perf.status();
    let proxy = e.perf.proxy.as_ref().is_some_and(|(_, p)|
        p.indexing.load(Acquire) && !p.owner.cancelled.load(Acquire));
    let file_status = e.file_context.as_ref().map(|owner| {
        if owner.cancelled.load(Acquire) { return "Cancelling file operation…".to_owned(); }
        let component = match e.diagnostics.operation {
            "media-import" => "Importing media",
            "scene-revision" => "Saving scene revision",
            "timeline-edit" => "Updating timeline",
            "media-relink" => "Relinking media",
            "undo-edit" => "Undoing edit",
            "redo-edit" => "Redoing edit",
            "retime" => "Updating playback speed",
            operation => operation,
        };
        let Some((project, revision)) = owner.project.zip(owner.revision) else {
            return format!("{component}…");
        };
        let handle = JobHandle {
            project_id: project.to_string(), revision: Revision(revision),
            job_id: e.diagnostics.job.to_string(),
        };
        let (done, total) = e.import_progress.as_ref()
            .and_then(|p| p.try_lock().ok().map(|p| (p.bytes, p.size))).unwrap_or_default();
        let current = TaskContext {
            project: e.session.project.map(|p| p.0),
            revision: e.session.project.map(|p| p.1),
            ..Default::default()
        };
        let job = JobProgress::Running(handle, done, Some(total));
        let notices = creator_ui::cc_054::summarize_background_jobs(&current, &[job]);
        match notices.as_ref().ok().and_then(|list| list.first()).map(|n| n.message_key.as_str()) {
            Some("job.progress") => format!("Checking media · {}%", u128::from(done) * 100 / u128::from(total)),
            Some("job.finalizing") => "Finalizing media…".to_owned(),
            Some(_) => format!("{component}…"),
            None => "Finishing work for an earlier revision…".to_owned(),
        }
    });
    let activity = if let Some(status) = &file_status {
        status.as_str()
    } else if let Some(status) = &progress {
        status.as_str()
    } else if proxy {
        "Indexing preview…"
    } else {
        e.info.as_str()
    };
    // Keep review and recovery messages in the existing timeline header.
    let context = e.session.caption_review_ms.map(|ms|
        format!("Review captions at {} · {}", clock(ms), activity))
        .or_else(|| (e.first_edit_help && e.first_undo_hint
            && (e.library || e.rail != 0 || (!can_dock_media && !e.media_drawer)))
            .then(|| format!("Undo in the top bar reverses your edit · {}", activity)));
    let status = context.as_deref().unwrap_or(activity);
    let action = if e.busy {
        Some(("Stop", M::Cancel))
    } else if progress.is_some() || proxy {
        None
    } else if e.perf.failed {
        Some(("Retry", M::Performance(Perf::Retry)))
    } else if let Some(id) = e.diagnostics.last_failure
        && !e.info.is_empty()
    {
        Some(("Report", M::Diagnostics(crate::diagnostics::Action::Problem(id))))
    } else {
        None
    };
    let has_audio = e.session.splices.as_deref().is_some_and(|cuts| cuts.iter().any(|p| p.lanes & 2 != 0))
        || loaded(e).is_some_and(|asset| asset.streams.iter().any(|s| s.kind == "audio"));
    let editing = ticks>0 || e.session.splices.is_some();
    let show_edits = editing || e.spotlight.as_ref()
        .is_some_and(|s| matches!(s.target, "copy" | "paste" | "delete"));
    let space = (if show_edits { 362. } else { 98. }) + if browsing {0.} else {90.};
    let compact = width-space < if has_audio { 710. } else { 520. };
    let mut head = row![title(if browsing {"Source"} else {"Timeline"})]
        .spacing(if compact { 6. } else { 14. })
        .align_y(Center);
    let mut notice = None;
    if !status.is_empty() {
        // Short windows and large reading sizes keep a full-width notice
        // inside the panel. A tooltip retains the complete message.
        let available = if compact {
            width - 30.
        } else {
            width - space - 252. - if has_audio { 195. } else { 0. } - if action.is_some() { 86. } else { 0. }
        };
        let label = short(status, (available / 8.).max(1.) as usize);
        let detail = if let Some(view) = &e.perf.result {
            let r = &view.output.report;
            let device = r
                .video
                .as_ref()
                .map_or("CPU", |v| v.route.selected.as_str());
            let source = if view.output.hit {
                "Cached"
            } else {
                "Analysis"
            };
            format!(
                "{status}\n{device}   /   {} CPU slots   /   {source}",
                r.threads
            )
        } else {
            status.to_owned()
        };
        let detail = if activity != e.info && !e.info.is_empty() {
            format!("{detail}\n{}", e.info)
        } else { detail };
        let message = tooltip(
            hint(label).height(19).wrapping(w::text::Wrapping::None),
            container(text(detail).size(12)).max_width((width - 44.).min(520.)),
            tooltip::Position::Top,
        )
        .style(quiet);
        if compact {
            notice = Some(message);
        } else {
            head = head.push(message);
        }
    } else if width - space >= 770. {
        head = head.push(hint(if loaded(e).is_some_and(|asset| asset.duration_ms > 0) {
            if e.select_range { "Select range · drag on a layer or the ruler" }
            else { "Drag the whole layer · Double-click and hold for one clip" }
        } else {
            "Click the timeline to choose an action"
        }));
    }
    head = head.push(horizontal_space());
    {
        if browsing {
            head = head.push(pill("Timeline", M::Sequence, 2).height(28));
        }
        if !browsing {
            head = head.push(
                pick_list(
                    vec!["Video", "Audio", "Music", "Narration", "Effects", "Graphics", "Parallax"],
                    None::<&'static str>,
                    M::AddTrack,
                )
                .placeholder(translate("+ Track"))
                .width(98)
                .padding([5, 9])
                .text_size(13)
                .style(|theme: &Theme, status| {
                    let state = if matches!(status, w::pick_list::Status::Active) {
                        button::Status::Active
                    } else {
                        button::Status::Hovered
                    };
                    let pill = style(theme, 1, state);
                    w::pick_list::Style {
                        text_color: pill.text_color,
                        placeholder_color: pill.text_color,
                        handle_color: pill.text_color,
                        background: pill.background.unwrap_or(Color::TRANSPARENT.into()),
                        border: pill.border,
                    }
                }),
            );
        }
    }
    if show_edits {
        for (name,action,help) in [
            ("Copy",M::CopyRange,"Drag on video, audio or across both. Shift-drag inside a splice."),
            ("Paste",M::PasteRange,"Insert both tracks at the playhead or replace one row."),
            ("Delete",M::DeleteRange,"Shift-drag the ruler for all layers or a row for one. Confirm to delete the selection."),
        ] {
            let unavailable = if !editing { Some("Load a clip to edit the timeline.") } else if e.busy || e.closing {
                Some("Wait for the file operation to finish.")
            } else if matches!(action, M::PasteRange) && e.clipboard.is_empty() {
                Some("Copy a range before pasting.")
            } else if !matches!(action, M::PasteRange)
                && e.viewer.range.is_none() && e.viewer.piece.is_none()
                && e.viewer.start == 0 && e.viewer.end == 0
                && !(matches!(action, M::DeleteRange) && e.selected_layer.is_some())
            {
                Some("Select a clip or range first.")
            } else { None };
            let control = pill(name, action.clone(), 1).width(if compact {53} else {64}).height(28)
                .on_press_maybe(unavailable.is_none().then_some(action));
            let id = match name { "Copy" => "copy", "Paste" => "paste", _ => "delete" };
            head = head.push(locate!(e, id, tooltip(control, text(unavailable.unwrap_or(help)).size(12),
                tooltip::Position::Top).style(quiet)));
        }
    }
    if has_audio && width-space>=520. {
        head=head.push(pill(ACOUSTIC_TRACING,open(ACOUSTIC_TRACING,"CC-118"),1).width(182).height(30));
    }
    if let Some((label, message)) = action {
        head = head.push(pill(label, message, 1).width(72).height(30));
    }
    head = head.push(locate!(e, "actions", act("More", "Actions", msg, 1).height(30)));
    if !browsing {
        let automatic=clock(ticks.max(0) as u64/48);
        let formatted=if e.time_dilation>0 {clock(ruler as u64/48)}else{String::new()};
        let value=e.dilation_input.as_deref().unwrap_or(&formatted);
        let input=text_input(&automatic,value).id("time-dilation")
            .on_input(M::TimeDilation).on_submit(M::EndDilation(true))
            .width(76).size(13).font(iced::Font::MONOSPACE).align_x(Center).padding([6,7])
            .style(|theme,status|w::text_input::Style {
                background:iced::color!(0x071725).into(),
                border:Border::default().rounded(6).width(1.).color(match status {
                    w::text_input::Status::Focused=>tone(theme,CYAN),
                    w::text_input::Status::Hovered=>tone(theme,SUB),
                    _=>tone(theme,LINE),
                }),
                icon:Color::WHITE,placeholder:Color::WHITE,value:Color::WHITE,
                selection:tone(theme,CYAN).scale_alpha(0.4),
            });
        let field:El=Element::new(MenuKeys {
            dilation_edit:e.dilation_input.is_some(),motion:false,active:false,
            content:input.into(),rename_bounds:None,spotlight:None,translation:Some(iced::Vector::ZERO),track:None,
        });
        head=head.push(tooltip(field,text("Time dilation · Minutes or MM:SS · Clear to fit all layers").size(12),
            tooltip::Position::Top).style(quiet));
    }
    let mut head = column![head].push_maybe(notice).spacing(2);
    // CC-54.03. Independent tasks retain their own cancellation route.
    // Never interrupt capture while its worker is sealing the take.
    let mut tray = row![].align_y(Center).spacing(7);
    let finalizing = matches!(e.recorder.status, Some(creator_ipc::capture::Update::Finalizing));
    if finalizing {
        tray = tray.push(hint("Finalizing recording · Keep the app open"));
    }
    if e.export.busy {
        tray = tray.push(hint(format!("Export · {:.0}% · {}", e.export.progress.clamp(0., 1.) * 100.,
            short(&e.export.status, 30))))
            .push(pill("Cancel export", M::Export(crate::export::Msg::Cancel), 1).width(110).height(26));
    }
    let cues = e.scene.operation == Some(super::SceneJob::Cues);
    let show_tray = finalizing || e.export.busy || progress.is_some() || proxy || cues;
    if let Some(status) = progress {
        tray = tray.push(hint(status)).push(pill("Stop analysis",
            M::Performance(Perf::Stop(e.perf.generation)), 1).height(26));
    }
    if proxy && let Some((id, slot)) = &e.perf.proxy {
        tray = tray.push(hint("Indexing preview…")).push(pill("Stop preview",
            M::Performance(Perf::StopProxy(*id, std::sync::Arc::downgrade(slot))), 1).height(26));
    }
    if cues {
        tray = tray.push(hint("Collecting transcript words…"))
            .push(pill("Stop transcript", M::Scene(super::SceneAction::Stop), 1).height(26));
    }
    if show_tray {
        head = head.push(scrollable(tray).direction(w::scrollable::Direction::Horizontal(Default::default())).height(32));
    }
    if e.auto_save_failed {
        let mut recovery = row![tooltip(hint(short(&e.auto_save_error,
            ((width - 210.) / 8.).max(8.) as usize)).wrapping(w::text::Wrapping::None),
            container(text(e.auto_save_error.clone()).size(12)).max_width(480),
            tooltip::Position::Top).style(quiet)].align_y(Center).spacing(6);
        if !e.busy {
            recovery = recovery.push(pill("Retry save", M::Save, 1).height(26))
                .push(pill("Save as…", M::SaveAs, 1).height(26));
        }
        head = head.push(recovery);
    }
    container(
        column![
            head,
            row![
                container(rail).width(46).height(Fill).style(quiet),
                area
            ]
            .spacing(10)
            .height(Fill)
        ]
        .spacing(6),
    )
    .width(Fill)
    .height(h)
    .padding([10, 15])
    .style(panel)
    .into()
}
/// CC-35 / CC-36 / CC-50. Explicit modal decisions with a cancel path that changes nothing.
fn prompt<'a>(e: &'a Editor, size: Size, window_size: Size, y: f32, x: f32) -> El<'a> {
    // CC-51.01 / CC-55.01. Flyout rows use the existing guarded commands;
    // the right column reflects the current user-defined shortcut map.
    let shortcut = |name: &str| {
        e.shortcuts.get(name).map(|chord| chord.split('+').map(|part| {
            match part.trim().to_ascii_lowercase().as_str() {
                "ctrl" | "control" => "Ctrl".into(),
                "cmd" | "command" | "meta" => "Cmd".into(),
                "alt" | "option" => "Alt".into(),
                "shift" => "Shift".into(),
                "comma" | "," => ",".into(),
                _ => part.trim().to_uppercase(),
            }
        }).collect::<Vec<String>>().join("+")).unwrap_or_default()
    };
    let menu_item = |label: &'static str, chord: String, command: M, enabled: bool| -> El<'a> {
        let mut item = button(row![text(label).size(13).width(Fill), text(chord).size(12)]
            .spacing(20).align_y(Center))
            .padding([7, 10]).width(Fill)
            .style(|theme, status| {
                let mut appearance = style(theme, 0, status);
                appearance.border = appearance.border.rounded(4.);
                if status == button::Status::Disabled {
                    appearance.text_color = tone(theme, SUB);
                }
                appearance
            });
        let id = match &command {
            M::Intent(Intent::New) => "new", M::Intent(Intent::Open) => "open",
            M::Intent(Intent::Quit) => "quit", M::Save => "save", M::SaveAs => "save-as",
            M::Import(None) => "import", M::Documentation => "docs", _ => "",
        };
        if enabled && e.command_enabled(&command) { item = item.on_press(M::MenuCommand(Box::new(command))); }
        locate!(e, id, item)
    };
    let menu: El<'a> = if let Some((pin, target)) = &e.recorder.challenge {
        use crate::recording::Action as A;
        let labels = ["microphone", "computer audio", "webcam", "screen recording"];
        let mut changes = Vec::new();
        for (value, verb) in [(true, "Allow"), (false, "Block")] {
            let names: Vec<_> = labels.iter().enumerate().filter_map(|(i, name)|
                (target[i] == value && target[i] != e.recorder.allowed[i]).then_some(*name)).collect();
            if !names.is_empty() {
                changes.push(format!("{verb} {}", names.join(", ")));
            }
        }
        let mut digits = row![].spacing(14);
        for i in 0..4 {
            let current = i == e.recorder.entered.len();
            let value = e.recorder.entered.get(i..i+1).unwrap_or("").to_owned();
            digits = digits.push(container(text(value).size(31)).center_x(52).center_y(61)
                .style(move |t| container::Style::default()
                    .background(tone(t, INK).scale_alpha(0.025))
                    .border(iced::Border::default().rounded(12.).width(if current {2.} else {1.})
                        .color(tone(t, if current {CYAN} else {SUB})))));
        }
        // Use a single keyboard/paste target across the four visual cells.
        let input = text_input("", &e.recorder.entered)
            .id(w::text_input::Id::new("record-pin"))
            .size(1).padding([30, 0]).width(Fill)
            .style(|_,_|w::text_input::Style{
                background:Color::TRANSPARENT.into(), border:Default::default(),
                icon:Color::TRANSPARENT,placeholder:Color::TRANSPARENT,
                value:Color::TRANSPARENT,selection:Color::TRANSPARENT})
            .on_input(|v| M::Record(A::Pin(v)))
            .on_submit(M::Record(A::Allow));
        let mut card = column![
            art(svg(ICON.clone()).width(56).height(56)),
            text("Confirm recording access").size(21).align_x(Center),
            text(changes.join("\n")).size(14).width(Fill).align_x(Center),
            text(format!("Enter {pin}")).size(14),
            stack![container(digits).center_x(Fill),input],
            hint("Local access ends when you quit. Change it in Settings → Security.").align_x(Center),
        ].width(Fill).spacing(14).align_x(Center);
        if !e.recorder.note.is_empty() {card = card.push(hint(e.recorder.note.clone()));}
        card.push(pill("Cancel", M::Record(A::Dismiss), 1).width(125)).into()
    } else if e.report_open && (e.report_busy || e.report_submitted) {
        // CC-54 / CC-55 / CC-58. Submission has its own visual state; keep
        // the fixed card bounds and the draft while the worker runs. The bar
        // schedules only widget redraws, never application-wide polling.
        let content_height = ((window_size.height * 0.90)
            .min((size.height - 16.).max(1.)) - 36.).max(1.);
        let status = if e.report_busy {
            column![
                title(if e.report_kind == "Bug" { "Submitting bug report…" } else { "Submitting feature request…" }),
                modal_card::loading_bar(e.modal.reduced),
                hint(e.report_status.as_str()),
            ].spacing(20)
        } else {
            // CC-48 / CC-55. Keep the supplied identity above the transparent
            // artwork; the larger report-specific message stays centered below.
            // Bound the brand row to the card, including on narrow windows.
            let brand_width = ((window_size.width * 0.80)
                .min((size.width - 16.).max(1.)) - 36.).clamp(1., 660.);
            let icon_size = (brand_width * 0.075).clamp(20., 44.);
            let brand = art(row![
                svg(ICON.clone()).width(icon_size).height(icon_size),
                w::image(WORDMARK.clone()).width((brand_width - icon_size - 12.).max(1.))
                    .height(icon_size).content_fit(iced::ContentFit::Contain),
            ].spacing(12).align_y(Center));
            column![
                container(brand).center_x(Fill),
                container(w::image(REPORT_THANK_YOU.clone()).width(Fill).height(Fill)
                    .content_fit(iced::ContentFit::Contain))
                    .width(Fill).max_width(520).height(Fill),
                text(e.report_status.as_str()).size(24).width(Fill).align_x(Center),
                hint("This window will close automatically.").width(Fill).align_x(Center),
            ].spacing(14).align_x(Center).width(Fill)
                .height(content_height.max(220.))
        };
        container(status).width(Fill)
            .center_y(content_height).into()
    } else if e.report_open {
        // CC-55. User-defined Help command. No automatic logs, paths,
        // recordings, or project data are attached to the public report.
        let selected_kind = if e.report_kind == "Bug" { "Report a Bug" } else { "Feature Request" };
        let editing = !e.report_busy && !e.report_submitted;
        use crate::diagnostics::{Action as A, GROUPS, LEVELS, PAGE};
        let s = &e.diagnostics;
        let p = &s.profile.prefs;
        let draft = &s.profile.draft;
        let msg = M::Diagnostics;
        let ctl = |label, action| pill(label, msg(action), 0).width(Fill).height(30);
        let field = |label, key, value: &'a str| {
            text_input(label, value)
                .size(13)
                .padding(8)
                .on_input(move |v| M::Diagnostics(A::Field(key, v)))
        };
        let check = |label, key, enabled| {
            checkbox(label, enabled)
                .size(16)
                .text_size(13)
                .on_toggle(move |_| M::Diagnostics(A::Toggle(key)))
        };
        // CC-55. Keep field state stable while editing. Pending and success
        // deliberately replace the form; an error returns the preserved draft.
        let dropdown: El<'a> = pick_list(
                ["Report a Bug", "Feature Request"],
                Some(selected_kind),
                |choice| match choice {
                    "Report a Bug" => M::ReportKind("Bug"),
                    _ => M::ReportKind("Feature request"),
                },
            )
            .text_size(14)
            .padding(10)
            .width(Fill)
            .into();
        let dropdown = if editing { dropdown } else { modal_card::inert(dropdown, true) };
        // CC-55. GitHub-style searchable multiselect with color and label
        // description, sourced from GET /repos/nexyra-builds/.../labels.
        // The selected report type owns its required classification label.
        let primary_label = if e.report_kind == "Bug" { "bug" } else { "enhancement" };
        let selected_count = 1 + e.report_selected_extra_labels.len();
        let mut labels_button = button(row![
            text(format!("Labels  ({selected_count} selected)")).size(13),
            horizontal_space(),
            // CC-55. Plain plus/minus remain legible with fallback fonts.
            text(if e.report_labels_open { "-" } else { "+" }).size(18).width(20).align_x(Center),
        ].align_y(Center)).width(Fill).padding(10).style(|t, s| style(t, 1, s));
        if !e.report_busy { labels_button = labels_button.on_press(M::ReportLabelsToggleDropdown); }
        let mut labels_view = column![labels_button].spacing(7);
        if e.report_labels_open {
            let query = e.report_label_search.trim().to_lowercase();
            let search_box = text_input("Search repository labels…", &e.report_label_search)
                .size(13)
                .padding(9)
                .width(Fill);
            let search_box = if e.report_busy {
                search_box
            } else {
                search_box.on_input(M::ReportLabelSearch)
            };
            if e.help_draft.is_some() {
                labels_view = labels_view.push(pill("Load GitHub labels", M::ReportLabelsRetry, 1).width(Fill));
            }
            labels_view = labels_view.push(search_box);
            let mut options = column![].spacing(4);
            let mut displayed = 0;
            for label in e.report_labels.iter() {
                if !query.is_empty() && !label.name.to_lowercase().contains(&query)
                    && !label.description.as_deref().unwrap_or("").to_lowercase().contains(&query)
                { continue; }
                let required = label.name == primary_label;
                let checked = required || e.report_selected_extra_labels.contains(&label.name);
                let mut choice = checkbox(label.name.clone(), checked).text_size(13);
                if !required && editing && label.name != "bug" && label.name != "enhancement" {
                    let name = label.name.clone();
                    choice = choice.on_toggle(move |_| M::ReportLabelToggle(name.clone()));
                }
                let color = u32::from_str_radix(&label.color, 16).unwrap_or(0x9bb0c3);
                let dot_color = Color::from_rgb8(
                    ((color >> 16) & 0xff) as u8,
                    ((color >> 8) & 0xff) as u8,
                    (color & 0xff) as u8,
                );
                let mut label_text = column![choice].spacing(2);
                if let Some(description) = label.description.as_deref() {
                    if !description.is_empty() {
                        label_text = label_text.push(hint(description.to_owned()));
                    }
                }
                if required {
                    label_text = label_text.push(hint("Required for this report type"));
                }
                let item = row![
                    text("●").size(18).style(move |_| w::text::Style { color: Some(dot_color) }),
                    label_text,
                ].align_y(Center).spacing(9);
                options = options.push(container(item).padding([5, 8]).width(Fill).style(quiet));
                displayed += 1;
                // Keep the modal responsive in repositories with many labels;
                // search can locate any label in the full fetched collection.
                if displayed >= 250 { break; }
            }
            if e.report_labels_loading {
                options = options.push(hint("Loading labels from GitHub…"));
            } else if displayed == 0 {
                options = options.push(hint("No matching repository labels."));
            }
            labels_view = labels_view.push(scroll_area(options).height(180).width(Fill));
            if !e.report_labels_error.is_empty() {
                labels_view = labels_view.push(hint(e.report_labels_error.clone()));
            }
            if e.report_labels_loading {
                labels_view = labels_view.push(hint("Loading the repository's live labels…"));
            } else if !e.report_labels_error.is_empty() {
                labels_view = labels_view.push(pill("Retry labels", M::ReportLabelsRetry, 1)
                    .on_press_maybe(editing.then_some(M::ReportLabelsRetry)));
            }
            let chosen = e.report_selected_extra_labels.iter().cloned()
                .collect::<Vec<_>>().join(", ");
            labels_view = labels_view.push(hint(if chosen.is_empty() {
                format!("Selected: {primary_label}")
            } else {
                format!("Selected: {primary_label}, {chosen}")
            }));
        }
        let title_field = text_input("Short, specific summary", &e.report_title)
            .id("report-title")
            .size(14).padding(10).width(Fill);
        let title_field = if !editing { title_field } else {
            title_field.on_input(M::ReportTitle)
        };
        let detail_field = w::text_editor(&e.report_details)
            .placeholder(translate("Describe what happened, or what you would like CC Pro to do…"))
            .size(13).height(140).padding(10);
        let detail_field = if !editing { detail_field } else {
            detail_field.on_action(M::ReportDetails)
        };
        if e.help_draft.is_none() {
            let fields = column![
                title(if e.report_kind == "Bug" { "Report a Bug" } else { "Feature Request" }),
                hint("Reports are public GitHub issues. Do not include passwords, private files, or personal information."),
                text("Report type").size(13),
                dropdown,
                labels_view,
                text("Title").size(13),
                title_field,
                hint(format!("GitHub title: {}{}",
                    if e.report_kind == "Bug" { "BUG: " } else { "FEATURE REQUEST: " },
                    if e.report_title.trim().is_empty() { "[your title]" } else { e.report_title.trim() })),
                text("Description").size(13),
                detail_field,
                hint(if e.report_unlimited {
                    "Developer UAT: no in-app submission limit. GitHub limits still apply."
                } else {
                    "Limit: 2 reports per rolling hour per local app user. Recorded in SQLite."
                }),
            ].spacing(10);
            // Reserve error space so validation messages do not move the footer.
            let status = scroll_area(hint(e.report_status.clone())).height(48).width(Fill);
            let cancel = pill(if e.report_submitted { "Close" } else { "Cancel" }, M::ReportClose, 0)
                .width(90).on_press_maybe((!e.report_busy).then_some(M::ReportClose));
            let submit = pill(if e.report_busy { "Submitting…" } else if e.report_submitted {
                "Submitted"
            } else { "Submit to GitHub" }, M::ReportSubmit, 2)
                .width(162).on_press_maybe(editing.then_some(M::ReportSubmit));
            fields.push(status).push(row![cancel, submit].spacing(10)).into()
        } else {
            let connected = p.repo == crate::diagnostics::DEFAULT_REPO
                || std::env::var_os("NEXYRA_GITHUB_TOKEN").is_some_and(|v| !v.is_empty());
            let fields = column![
                dropdown,
                title_field,
                detail_field,
                field(
                    if draft.feature {
                        "What problem would this solve?"
                    } else {
                        "Expected behavior (optional)"
                    },
                    "expected",
                    &draft.expected
                ),
                field(
                    if draft.feature {
                        "How should it work?"
                    } else {
                        "Steps to reproduce (optional)"
                    },
                    "steps",
                    &draft.steps
                )
            ]
            .spacing(8);
            let fields = if draft.feature {
                fields
            } else {
                fields.push(field("Severity (optional)", "severity", &draft.severity))
            };
            let fields = fields
                .push(labels_view)
                .push(hint("Review the redacted text before sharing."));
            let content: El<'a> = if s.preview {
                let (subject, body) = s.review.as_ref();
                let mut chunk = 0;
                let mut sections = Vec::new();
                while chunk < body.len() {
                    let end = body.floor_char_boundary((chunk + 8192).min(body.len()));
                    sections.push(&body[chunk..end]);
                    chunk = end;
                }
                let subject = crate::github_report_issue_title(e.report_kind, subject)
                    .unwrap_or_else(|_| subject.clone());
                let labels = std::iter::once(primary_label)
                    .chain(e.report_selected_extra_labels.iter().map(String::as_str))
                    .collect::<Vec<_>>()
                    .join(", ");
                let mut review = column![hint(if let Some(n) = s.attach {
                    format!("Public comment · {} #{n}", p.repo)
                } else {
                    format!("New public issue · {} · {}", p.repo, labels)
                })]
                .spacing(6);
                if p.valid() && connected {
                    review = review.push(ctl("Check similar issues", A::Lookup(false)));
                    for (id, name) in &s.similar {
                        review = review.push(
                            checkbox(
                                format!("Attach to #{id} · {}", short(name, 60)),
                                s.attach == Some(*id),
                            )
                            .size(14)
                            .text_size(12)
                            .on_toggle(move |_| M::Diagnostics(A::Attach(*id))),
                        );
                    }
                }
                if sections.len() > 1 {
                    review = review.push(
                        row![
                            ctl("Previous", A::Section(s.section.saturating_sub(1))),
                            hint(format!("{} / {}", s.section + 1, sections.len())),
                            ctl("Next", A::Section((s.section + 1).min(sections.len() - 1)))
                        ]
                        .spacing(6)
                        .align_y(Center),
                    );
                }
                let part = sections.get(s.section).copied().unwrap_or_default();
                column![
                    review,
                    text(format!("# {subject}\n\n{part}"))
                        .size(13)
                        .font(iced::Font::MONOSPACE),
                    hint(if e.report_unlimited {
                        "Developer mode. GitHub limits apply."
                    } else {
                        "Up to two submissions per rolling hour."
                    })
                ]
                .spacing(10)
                .into()
            } else {
                fields.into()
            };
            let mut composer = column![
                title("Report an issue"),
                text(format!(
                    "{} · {} diagnostic {} selected",
                    if draft.title.trim().is_empty() || draft.description.trim().is_empty() {
                        "Draft"
                    } else {
                        "Ready for review"
                    },
                    draft.selected.len(), if draft.selected.len() == 1 { "entry" } else { "entries" }
                ))
                .size(13),
                check("Include system information", "system", draft.system),
                scroll_area(container(content).padding([0, 6]).width(Fill)).height(Fill),
            ]
            .spacing(8);
            if !e.report_status.is_empty() {
                composer = composer.push(hint(e.report_status.clone()));
            }
            if !s.status.is_empty() {
                composer = composer.push(hint(s.status.clone()));
            }
            if s.preview {
                composer = composer
                    .push(
                        row![
                            ctl("Copy Markdown", A::Copy),
                            ctl("Export report", A::Export("report"))
                        ]
                        .spacing(6),
                    )
                    .push(
                        pill(
                            if s.attach.is_some() {
                                "Post comment to GitHub"
                            } else {
                                "Submit to GitHub"
                            },
                            M::ReportSubmit,
                            2,
                        )
                        .width(Fill)
                        .on_press_maybe(
                            (editing && p.valid() && connected)
                                .then_some(M::ReportSubmit),
                        ),
                    );
                if !connected {
                    composer = composer.push(hint("Offline · Set NEXYRA_GITHUB_TOKEN to submit."));
                }
            }
            composer = composer.push(
                row![
                    pill("Close", M::ReportClose, 0).width(Fill),
                    pill(
                        if s.preview {
                            "Edit draft"
                        } else {
                            "Review report"
                        },
                        msg(A::Preview),
                        1
                    )
                    .width(Fill)
                ]
                .spacing(6),
            );
            let mut left = column![
                row![
                    title("Diagnostics"),
                    horizontal_space(),
                    pill(
                        if s.options {
                            "Back to logs"
                        } else {
                            "Log settings"
                        },
                        msg(A::Options),
                        1
                    )
                    .width(114),
                    pill("Refresh", msg(A::Refresh), 0)
                ]
                .align_y(Center)
                .spacing(6)
            ]
            .spacing(8);
            if s.options {
                let settings=column![
                    hint(format!("Local database · {} KiB. The last 128 export events stay in memory for this session. Other routine events last one minute. Failures expire after {} days.",s.usage.div_ceil(1024),p.days)),
                    row![text("Minimum level").width(Fill),pick_list(LEVELS,LEVELS.get(p.level).copied(),|v|M::Diagnostics(A::Set("minimum",LEVELS.iter().position(|&l|l==v).unwrap_or(1))))].align_y(Center),
                    row![text("Failure retention in days").width(Fill),w::pick_list([1usize,3,7],Some(p.days),|n|M::Diagnostics(A::Set("days",n)))].align_y(Center),
                    row![text("Failure data limit in MiB").width(Fill),w::pick_list([1usize,4,8,16],Some(p.mib),|n|M::Diagnostics(A::Set("mib",n)))].align_y(Center),
                    check("Rotate oldest failures at the limit","rotate",p.rotate),
                    check("Detailed hardware information","hardware",p.hardware),
                    check("Performance context","performance",p.performance),
                    check("Record local panic diagnostics","crash",p.crash),
                    row![ctl("Open log folder",A::Folder),ctl(if s.clear{"Cancel"}else{"Clear logs"},A::Clear)].spacing(6),
                ].spacing(12);
                let settings = if s.clear {
                    settings
                        .push(pill("Confirm clearing local logs", msg(A::ConfirmClear), 1).width(Fill))
                } else {
                    settings
                };
                left = left.push(
                    scroll_area(
                        settings
                            .push(title("GitHub"))
                            .push(hint(if !p.valid() {
                                "Enter owner/repository."
                            } else if p.repo == crate::diagnostics::DEFAULT_REPO {
                                "Built-in reporter · Access unverified."
                            } else if connected {
                                "Local token configured. Access unverified."
                            } else {
                                "No local token configured. Copy and export work offline."
                            }))
                            .push(field("owner/repository", "repo", &p.repo))
                            .push(field(
                                "Default labels, comma separated",
                                "labels",
                                &p.default_labels,
                            ))
                            .push(check(
                                "Start new drafts as feature requests",
                                "default",
                                p.default_feature,
                            ))
                            .push(hint(format!(
                                "Last submission · {} {}",
                                if s.profile.submitted.is_empty() {
                                    "None"
                                } else {
                                    &s.profile.submitted
                                },
                                s.profile.issue_state
                            )))
                            .push_maybe(
                                (!s.profile.submitted.is_empty()
                                    && p.valid()
                                    && connected)
                                .then(|| ctl("Refresh issue status", A::Lookup(true))),
                            )
                            .padding(8),
                    )
                    .height(Fill),
                );
            } else {
                let types: Vec<_> = std::iter::once("All types").chain(GROUPS).collect();
                let levels: Vec<_> = std::iter::once("All levels").chain(LEVELS).collect();
                let sorts = ["Timestamp", "Severity", "Component"];
                let sort = pick_list(sorts, Some(sorts[s.sort]), move |v| {
                    M::Diagnostics(A::Set(
                        "sort",
                        sorts.iter().position(|&x| x == v).unwrap_or(0),
                    ))
                })
                .text_size(12);
                left = left
                    .push(
                        row![
                            field("Search logs", "search", &s.search)
                                .width(iced::Length::FillPortion(2)),
                            field("From YYYY-MM-DD", "from", &s.from),
                            field("To YYYY-MM-DD", "until", &s.until)
                        ]
                        .spacing(5),
                    )
                    .push(
                        row![
                            pick_list(types.clone(), Some(types[s.group]), |v| M::Diagnostics(
                                A::Set(
                                    "group",
                                    GROUPS.iter().position(|&x| x == v).map_or(0, |n| n + 1)
                                )
                            ))
                            .text_size(12)
                            .width(Fill),
                            pick_list(levels.clone(), Some(levels[s.level]), |v| M::Diagnostics(
                                A::Set(
                                    "level",
                                    LEVELS.iter().position(|&x| x == v).map_or(0, |n| n + 1)
                                )
                            ))
                            .text_size(12),
                            sort,
                            pill(
                                if s.reverse { "↑" } else { "↓" },
                                msg(A::Toggle("order")),
                                1
                            )
                            .width(35)
                        ]
                        .spacing(5),
                    )
                    .push(
                        row![
                            ctl("Select page", A::Visible),
                            ctl("All matching", A::Matching),
                            ctl("Clear selection", A::None)
                        ]
                        .spacing(5),
                    );
                let pages = s.expanded.len().div_ceil(PAGE).max(1);
                let mut table = column![
                    container(text(s.system()).size(12))
                        .width(Fill)
                        .padding(8)
                        .style(quiet)
                ]
                .spacing(6);
                if s.matched.is_empty() {
                    table = table.push(hint("No matching entries. Dates use UTC."));
                }
                let visible = s.visible().collect::<Vec<_>>();
                for (g, [debug, info, warn, err]) in s.counts.into_iter().enumerate() {
                    let count = debug + info + warn + err;
                    if count == 0 {
                        continue;
                    }
                    let collapsed = s.collapsed.contains(&g);
                    let name = format!(
                        "{} {} ({count}) · {err} errors · {warn} warnings · {info} info · {debug} debug",
                        if collapsed { "+" } else { "−" },
                        GROUPS[g]
                    );
                    table = table.push(
                        button(text(name).size(13))
                            .padding(7)
                            .width(Fill)
                            .style(|t, b| style(t, 1, b))
                            .on_press(msg(A::Collapse(g))),
                    );
                    for &entry in visible.iter().filter(|v| v.group == g) {
                        let id = entry.id;
                        let op = entry.operation;
                        let item = column![
                            row![
                                text(entry.stamp()).size(12),
                                text(LEVELS[entry.level]).size(12),
                                text(entry.component.clone()).size(12)
                            ]
                            .spacing(10),
                            hint(format!(
                                "{} · {} · {}",
                                entry.code, entry.source, entry.function
                            )),
                            text(entry.message.clone()).size(13),
                            row![
                                checkbox("Add to GitHub Issue", draft.selected.contains(&id))
                                    .size(15)
                                    .text_size(12)
                                    .on_toggle(move |_| M::Diagnostics(A::Select(id))),
                                horizontal_space(),
                                checkbox(
                                    "Related logs",
                                    s.related
                                        .get(&op)
                                        .is_some_and(|(total, selected)| total == selected)
                                )
                                .size(15)
                                .text_size(12)
                                .on_toggle(move |_| M::Diagnostics(A::Related(op)))
                            ]
                            .align_y(Center)
                        ]
                        .spacing(6);
                        table = table.push(container(item).width(Fill).padding(9).style(quiet));
                    }
                }
                left = left
                    .push(scroll_area(container(table).width(Fill).padding([0, 6])).height(Fill))
                    .push(
                        row![
                            pill("Previous", msg(A::Page(s.page.saturating_sub(1))), 0).on_press_maybe(
                                (s.page > 0).then_some(msg(A::Page(s.page.saturating_sub(1))))
                            ),
                            horizontal_space(),
                            hint(format!(
                                "{} matches · {} / {pages}",
                                s.matched.len(),
                                s.page + 1
                            )),
                            horizontal_space(),
                            pill("Next", msg(A::Page(s.page + 1)), 0).on_press_maybe(
                                (s.page + 1 < pages).then_some(msg(A::Page(s.page + 1)))
                            )
                        ]
                        .align_y(Center),
                    )
                    .push(
                        row![
                            ctl("Export all", A::Export("all")),
                            ctl("Export selected", A::Export("selected")).on_press_maybe(
                                (!draft.selected.is_empty()).then_some(msg(A::Export("selected")))
                            )
                        ]
                        .spacing(6),
                    )
                    .push(hint(
                        "Log exports include system information. Reports use your selection.",
                    ));
            }
            if !s.ready {
                column![
                    title("Loading local diagnostics…"),
                    pill("Close", M::ReportClose, 0)
                ]
                .spacing(12)
                .into()
            } else {
                row![
                    left.width(iced::Length::FillPortion(3)),
                    composer.width(iced::Length::FillPortion(2))
                ]
                .spacing(18)
                .height(Fill)
                .into()
            }
        }
    } else if let Some(issues) = &e.dependency_issues {
        let mut rows = column![title("Portable dependencies need attention")].spacing(10);
        for issue in issues.iter() {
            rows = rows.push(hint(issue.clone()));
        }
        rows.push(hint("Resolve these items and create the snapshot again."))
            .push(pill("Close", M::Cancel, 1))
            .into()
    } else if let Some(review) = &e.portable_review {
        // CC-31.03. Approve the exact reviewed v1 digest in the existing
        // project-open dialog. Dismissal never authorizes file access.
        let legacy = review.destination.is_none();
        let mut rows = column![
            title(if legacy { "Open a version 1 copy" } else { "Locate required originals" }),
            hint(if legacy { "Version 1 kept some settings in the browser. Use these settings for the new copy?" }
                else { "This snapshot needs the original files listed below before it can be reopened." }),
        ]
        .spacing(10);
        for issue in &review.issues {
            rows = rows.push(hint(issue.clone()));
        }
        if !e.info.is_empty() {
            rows = rows.push(hint(e.info.clone()));
        }
        rows.push(hint(if legacy { "The original project stays unchanged." }
            else { "Choose the originals together, or add them in several selections. Each file is checked by content." }))
            .push(row![
                pill("Cancel", M::Cancel, 1),
                pill(if legacy { "Create copy" } else { "Choose originals" }, M::ResolvePortable, 2).width(160),
            ].spacing(10)).into()
    } else if let Some(preview) = &e.relink {
        let mut rows = column![
            title("Review original locations"),
            hint("Select a verified candidate for each source to reconnect. Apply records one reversible project edit."),
        ].spacing(12);
        for (source_index, source) in preview.sources.iter().enumerate() {
            let mut source_rows = column![
                text(source.original.to_string_lossy().into_owned()).size(13),
                hint(source.state),
            ]
            .spacing(7);
            for notice in &source.notices {
                source_rows = source_rows.push(hint(notice.clone()));
            }
            for (candidate_index, candidate) in source.candidates.iter().enumerate() {
                let details = candidate
                    .metadata
                    .as_ref()
                    .map(|(format, duration, width, height)| {
                        if *width == 0 {
                            format!(
                                "{format} · {} · {} bytes",
                                clock(*duration),
                                candidate.bytes
                            )
                        } else {
                            format!(
                                "{format} · {width} × {height} · {} · {} bytes",
                                clock(*duration),
                                candidate.bytes
                            )
                        }
                    })
                    .unwrap_or_else(|| format!("{} bytes", candidate.bytes));
                let hash = candidate
                    .sha256
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                let selected = source.selected == Some(candidate_index);
                let content = column![
                    text(candidate.path.to_string_lossy().into_owned()).size(13),
                    hint(details),
                    hint(format!("SHA-256 {hash}")),
                    hint(if selected {
                        "Selected"
                    } else if candidate.verified {
                        "Verified — select this location"
                    } else {
                        "Not verified"
                    }),
                ]
                .spacing(5);
                let mut choice = button(content)
                    .padding(11)
                    .width(Fill)
                    .style(move |theme, state| style(theme, if selected { 2 } else { 1 }, state));
                if candidate.verified && !e.busy {
                    choice = choice.on_press(M::RelinkChoice(source_index, candidate_index));
                }
                source_rows = source_rows.push(choice);
            }
            rows = rows.push(container(source_rows).padding(12).width(Fill).style(quiet));
        }
        if !e.info.is_empty() {
            rows = rows.push(hint(e.info.clone()));
        }
        let mut apply = button(text("Apply relink").size(13))
            .padding([9, 18])
            .style(|theme, state| style(theme, 2, state));
        if !e.busy
            && preview
                .sources
                .iter()
                .any(|source| source.selected.is_some())
        {
            apply = apply.on_press(M::ApplyRelink);
        }
        rows.push(
            row![
                pill(if e.busy { "Stop" } else { "Cancel" }, M::Cancel, 1),
                apply
            ]
            .spacing(10),
        )
        .into()
    } else if e.portable {
        let mut rows = column![
            title("Create portable project"),
            hint("Include the selected originals with this project revision. Other originals remain external and must be located when reopening."),
            row![
                pill("Select all", M::PortableAll(true), 1).width(118),
                pill("Snapshot only", M::PortableAll(false), 1).width(138),
            ].spacing(10),
        ].spacing(12);
        for asset in e.session.items.iter() {
            if let Some(id) = asset.source_id {
                let selected = e.portable_sources.contains(&id);
                let mut choice = w::checkbox(asset.name(), selected).size(18);
                if !e.busy {
                    choice = choice.on_toggle(move |value| M::PortableSource(id, value));
                }
                rows = rows.push(choice);
                rows = rows.push(hint(asset.path.to_string_lossy().into_owned()));
                if let Some(status) = asset.unavailable {
                    rows = rows.push(hint(status));
                }
            }
        }
        rows = rows.push(hint("Required subtitles, graphics, allowed fonts, animation sources, credits and dependency versions travel with the snapshot."));
        if !e.info.is_empty() {
            rows = rows.push(hint(e.info.clone()));
        }
        rows.push(
            row![
                pill(if e.busy { "Stop" } else { "Cancel" }, M::Cancel, 1),
                pill("Create snapshot", M::CreatePortable, 2).width(155),
            ]
            .spacing(10),
        )
        .into()
    } else if let Some(Intent::DeleteTime { from, to, mask, track, splice, .. }) = &e.confirm {
        let time = |tick: i64| format!("{}.{:03}", clock((tick / 48) as u64), tick / 48 % 1000);
        let layer = |id| {
            e.session.rows.iter().find(|r| r.0 == id).map(|r|r.1.clone()).unwrap_or_else(|| match id {
                0 => "Graphics".to_owned(),
                1 => "Video".into(),
                2 => "Audio".into(),
                3 => "Music".into(),
                4 => "Narration".into(),
                5 => "Effects".into(),
                n => format!("Audio {}", n - 1),
            })
        };
        let scope = match mask {
            7 => "all layers, including hidden rows".into(),
            3 => format!("“{}” and “{}”", layer(1), layer(2)),
            _ if *track != 0 => format!("“{}”", layer(2 + u64::from(*track))),
            4 => format!("“{}”", layer(0)),
            2 => format!("“{}”", layer(2 + u64::from(*track))),
            _ => format!("“{}”", layer(1)),
        };
        let impact = if splice.is_some() && *mask != 3 {
            "Other clips stay in place."
        } else if *mask == 7 {
            "Later clips move left on all layers to close the gap."
        } else {
            "Later clips move left on the selected layers only."
        };
        column![
            title(if splice.is_some() { "Delete clip?" } else { "Delete time range?" }),
            text(format!("Delete {} – {} from {scope}?", time(*from), time(*to))),
            hint(impact),
            // The exact ripple summary belongs to this selection and head.
            // Avoid rescanning every clip for each redraw while confirming.
            w::lazy((e.media_revision,*from,*to,*mask,*track,*splice,e.appearance.active.language), move |_| {
                if splice.is_some() && *mask != 3 { return hint(""); }
                let mut shifted = e.session.splices.iter().flat_map(|c| c.iter())
                    .filter(|p| p.start + p.len > *to && (*mask == 7 ||
                        p.lanes & mask != 0 && p.track.unwrap_or_default() == *track));
                let mut preview = shifted.by_ref().take(4).map(|p| {
                    let old = p.start.max(*to);
                    format!("#{}   {} → {}",p.id,time(old),time(old-(*to-*from)))
                }).collect::<Vec<_>>();
                let rest = shifted.count();
                if rest > 0 { preview.push(format!("and {rest} more")); }
                hint(preview.join("\n"))
            }),
            row![pill("Cancel", M::Cancel, 1), pill("Delete", M::Discard, 2)].spacing(10),
        ].spacing(16).into()
    } else if let Some(Intent::DeleteSignal(slot,index,_))=&e.confirm {
        if let Some(a)=&e.acoustic {
            let signal=if *slot==0 && a.tracking {"Unresolved"}else{acoustic::NAMES[*slot]};
            let mut dialog=column![title("Delete signal from preview?"),
                text(if let Some(event)=&a.spike {format!("Remove only this event at {:.3} s? Other occurrences will be preserved.",event.at as f64/48000.)}
                    else {format!("Remove “{signal}” throughout this audio clip, including outside the highlight?")})].spacing(14);
            if a.clips.len()>1 && a.spike.is_none() {
                dialog=dialog.push(w::pick_list(a.clips.iter().map(|p|p.1.clone()).collect::<Vec<_>>(),
                    a.clips.get(*index).map(|p|p.1.clone()),M::SignalTarget).text_shaping(Shaping::Advanced).width(Fill));
            } else if let Some((_,name))=a.clips.get(*index) {
                dialog=dialog.push(w::text(name.clone()).shaping(Shaping::Advanced).size(14).wrapping(w::text::Wrapping::Glyph));
            }
            dialog.push(hint(if *slot==10 {
                "This removes estimated interference at the selected isolation strength. Some speech may be affected."
            } else if *slot==0 && a.tracking {
                "Unresolved includes all unmatched voices. Sounds grouped together here will be removed together."
            } else if *slot==0 {
                "Speech includes all voices. Cancel and use Track voices to target an individual speaker."
            } else {
                "This is an estimate. Sounds mixed into the same signal may also be affected."
            })).push(hint("Listen first. Only Add to timeline commits the change. The original file stays untouched."))
                .push(row![pill("Cancel",M::Cancel,1),pill("Delete",M::Discard,2)].spacing(10)).into()
        } else {column![hint("The audio selection changed."),pill("Close",M::Cancel,1)].into()}
    } else if let Some(Intent::UnplaceMedia(index,_)) = &e.confirm {
        column![title("Remove from timeline?"),
            w::text(e.session.items.get(*index).map(|a|a.name()).unwrap_or_default()).shaping(Shaping::Advanced),
            hint("All placements of this file will be removed. The original stays in Project media."),
            row![pill("Cancel",M::Cancel,1),pill("Remove",M::Discard,2)].spacing(10)
        ].spacing(16).into()
    } else if let Some(Intent::CaptionShare(track,target,_))=&e.confirm {
        column![
            title(if target.is_some(){"Translate captions?"}else{"Transcribe narration?"}),
            w::text(if let Some(lang)=target {creator_ui::cc_057::LABELS[*lang].to_string()}
                else{format!("{} · {}",track+1,e.session.rows.iter().find(|r|r.0==2+u64::from(*track)).map_or("Audio",|r|r.1.as_str()))})
                .shaping(Shaping::Advanced),
            hint(if target.is_some(){"Send the displayed transcript, including edits, to OpenAI for translation? API charges apply."}
                else{"Send the entire selected audio track to OpenAI for transcription? API charges apply."}),
            hint("A new draft will replace the current draft. Review it before applying captions."),
            row![pill("Cancel",M::Cancel,1),pill("Send",M::Discard,2)].spacing(10)
        ].spacing(16).into()
    } else if let Some(Intent::DeleteMedia(_,name,_)) = &e.confirm {
        column![
            title("Delete from project?"),
            w::text(short(name, 80)).shaping(Shaping::Advanced).wrapping(w::text::Wrapping::Glyph),
            text("Remove this file and all its timeline segments?"),
            hint("The original file will stay on disk."),
            row![pill("Cancel", M::Cancel, 1), pill("Delete", M::Discard, 2)].spacing(10),
        ].spacing(16).into()
    } else if let Some(Intent::DeleteLayer(_,name)) = &e.confirm {
        column![
            title("Delete layer?"),
            w::text(name.as_str()).shaping(Shaping::Advanced).wrapping(w::text::Wrapping::Glyph),
            hint("This removes its clips from the timeline. The source files stay in your project."),
            row![pill("Cancel", M::Cancel, 1),pill("Delete layer", M::Discard, 2).width(Fill)].spacing(10),
        ].spacing(16).into()
    } else if e.confirm.is_some() {
        column![
            title("Save your project?"),
            hint("Save before continuing, or discard the changes."),
            row![
                pill("Cancel", M::Cancel, 1),
                pill("Discard", M::Discard, 1),
                pill("Save", M::ConfirmSave, 2)
            ]
            .spacing(10)
        ]
        .spacing(18)
        .into()
    } else if e.menu == Some("Shortcuts") {
        // CC-55.03–04. The draft has its own lifetime. Apply validates all
        // chords against the mapped service, then saves atomically; Cancel
        // retains the working map. Text input never captures its own shortcut.
        let mut list = column![title("Keyboard shortcuts"),
            hint("Use Ctrl/Cmd+key with optional Shift or Alt. Changes apply after Save."),
            hint(format!("While this window is focused, use {} for start or pause and {} to finish. Open a preview first.",
                e.shortcuts.get("take").filter(|s| !s.is_empty()).map_or("the Record controls", String::as_str),
                e.shortcuts.get("finish").filter(|s| !s.is_empty()).map_or("Stop", String::as_str))),
            hint("F6 focuses timeline position. Shift+F6 focuses media search."),
            hint("↑ / ↓ select clips. ← / → step one frame. Shift steps ten. Alt nudges a selected clip."),
        ].spacing(8);
        for &(_, rows) in SHORTCUTS {
            for &(name, keys, _, label, _) in rows {
                if !keys.starts_with("Primary+") { continue; }
                let value = e.shortcut_draft.get(name).cloned().unwrap_or_default();
                let control = text_input("Ctrl+Key", &value)
                    .id(w::text_input::Id::new(format!("shortcut-{name}")))
                    .on_input(move |text| M::ShortcutEdit(name, text))
                    .size(13).padding(7).width(156);
                list = list.push(row![text(label).size(12).width(Fill), control]
                    .align_y(Center).spacing(8));
            }
        }
        if !e.info.is_empty() { list = list.push(hint(e.info.clone())); }
        list.push(row![
            pill("Cancel", M::Menu("Shortcuts"), 0),
            pill("Defaults", M::ShortcutDefaults, 1),
            pill("Save", M::ShortcutApply, 2)
        ].spacing(8)).into()
    } else if e.menu == Some("Recent") {
        // CC-50/51. Keep filenames and locations readable against the
        // light flyout. The last folder distinguishes repeated draft names.
        let recent_row = |_: &Theme, status: button::Status| button::Style {
            background: match status {
                button::Status::Hovered => Some(iced::color!(0xcfe6ff).into()),
                button::Status::Pressed => Some(iced::color!(0xb4d7fa).into()),
                _ => None,
            },
            text_color: if status == button::Status::Disabled {
                iced::color!(0x526074)
            } else {
                Color::BLACK
            },
            border: Border::default().rounded(6),
            ..Default::default()
        };
        let mut list = column![
            button(
                row![
                    glyph("Back").width(16).height(16).style(|_, _| svg::Style {
                        color: Some(Color::BLACK)
                    }),
                    text("Open Recent").size(16)
                ]
                .align_y(Center)
                .spacing(10)
            )
            .padding([9, 10])
            .width(Fill)
            .style(recent_row)
            .on_press(M::File),
            container(Space::new(Fill, 1))
                .style(|_| container::Style::default().background(iced::color!(0xababab))),
        ]
        .spacing(4);
        let notice = |value: String| container(text(value).size(13).color(Color::BLACK)).padding([10, 12]);
        match &e.recent_projects {
            None => list = list.push(notice("Loading recent projects…".into())),
            Some(Err(reason)) => list = list.push(notice(reason.clone())),
            Some(Ok(paths)) if paths.is_empty() => list = list.push(notice("No recent projects yet.".into())),
            Some(Ok(paths)) => {
                for path in paths {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    let folder = path
                        .parent()
                        .unwrap_or_else(|| std::path::Path::new(""))
                        .display()
                        .to_string();
                    let abbreviated = folder.chars().count() > 46;
                    let location = if abbreviated {
                        let tail: String = folder.chars().rev().take(43).collect();
                        let tail = tail.chars().rev().collect::<String>();
                        let from = tail.find(std::path::MAIN_SEPARATOR).unwrap_or(0);
                        format!("…{}", &tail[from..])
                    } else {
                        folder
                    };
                    let item = button(
                        row![
                            glyph("Media").width(17).height(17).style(|_, _| svg::Style {
                                color: Some(iced::color!(0x185aa8))
                            }),
                            column![
                                text(short(&name, 36)).size(15)
                                    .color(if e.busy { iced::color!(0x526074) } else { iced::color!(0x2f414f) })
                                    .font(iced::Font { weight: iced::font::Weight::Bold, ..iced::Font::DEFAULT })
                                    .wrapping(w::text::Wrapping::Glyph),
                                text(location).size(13).color(iced::color!(0x52575c))
                                    .font(iced::Font::DEFAULT)
                                    .wrapping(w::text::Wrapping::Glyph),
                            ]
                            .spacing(3)
                        ]
                        .spacing(10)
                        .align_y(Center),
                    )
                    .width(Fill)
                    .padding([9, 10])
                    .style(recent_row)
                    .on_press_maybe(
                        (!e.busy).then(|| M::MenuCommand(Box::new(M::Intent(Intent::OpenPath(path.clone()))))),
                    );
                    list = if abbreviated || name.chars().count() > 36 {
                        list.push(
                            tooltip(
                                item,
                                container(
                                    text(path.display().to_string())
                                        .size(12)
                                        .wrapping(w::text::Wrapping::Glyph),
                                )
                                .max_width(340),
                                tooltip::Position::Right,
                            )
                            .padding(8)
                            .gap(12)
                            .style(|_| {
                                container::Style::default()
                                    .background(iced::color!(0xeaf4ff))
                                    .color(Color::BLACK)
                                    .border(
                                        Border::default()
                                            .rounded(6)
                                            .width(1)
                                            .color(iced::color!(0x9cbbd7)),
                                    )
                            }),
                        )
                    } else {
                        list.push(item)
                    };
                }
            }
        }
        list.into()
    } else if e.menu == Some("Versions") {
        // CC-32 / CC-36 / CC-51. Keep cached full labels on one line. A
        // horizontal scroller preserves long operation names on small windows.
        let mut entries = column![].spacing(3);
        let available = !e.busy && !e.project_processing();
        for version in e.session.versions.iter().take(12) {
            let active = e.session.active_version == Some(version.sequence);
            let mut item = button(row![
                text(version.display.clone()).size(13).wrapping(w::text::Wrapping::None),
                text(if active { "Active" } else { "" }).size(11),
            ].spacing(12).align_y(Center)).padding([9, 10])
                .style(move |theme, status| style(theme, if active { 2 } else { 0 }, status));
            if available {
                item = item.on_press(M::History(super::versions::Msg::Restore(version.sequence)));
            }
            entries = entries.push(item);
        }
        let mut menu = column![
            title("State Manager"),
            hint("A changed project is preserved every five minutes. Restoring also protects your current state."),
        ].spacing(8);
        if e.history.loading && e.session.versions_loaded.is_none() {
            menu = menu.push(hint("Loading version history…"));
        } else if e.session.versions.is_empty() {
            menu = menu.push(hint("No historical versions yet."));
        } else {
            menu = menu.push(scrollable(entries).direction(w::scrollable::Direction::Horizontal(
                w::scrollable::Scrollbar::default())));
        }
        if e.history.snapshot_in_flight { menu = menu.push(hint("Saving a historical version…")); }
        if e.history.pending { menu = menu.push(hint("A snapshot is waiting for the active operation to finish.")); }
        if !e.history.status.is_empty() { menu = menu.push(hint(e.history.status.clone())); }
        menu.into()
    } else if e.menu == Some("Help") {
        let documentation = option_env!("NEXYRA_DOCS_URL")
            .is_some_and(|url| url.starts_with("https://") && url.len() <= 2048
                && !url.chars().any(char::is_whitespace));
        let mut items = column![
            menu_item("First edit tips", String::new(), M::FirstEditHelp, !e.auto_save_pending),
            menu_item("Try the sample", String::new(), M::Intent(Intent::Sample), !e.busy),
            menu_item("Documentation", "F1".into(), M::Documentation, documentation),
            menu_item("Report a bug or request a feature…", String::new(), M::ReportOpen(false),
                !matches!(e.after_save, Some(Intent::Quit))),
        ].spacing(2);
        if !documentation {
            items = items.push(container(hint("Documentation coming soon")).padding([4, 10]));
        }
        items.into()
    } else if let Some(section) = e.menu {
        // CC-55.01. These are views of the same native editor messages used
        // by the header, rail and shortcuts, never separate mutations.
        // Unsupported editing features are not represented as enabled actions.
        let mut list = column![title(section)].spacing(6);
        let actions: Vec<(&'static str, M)> = match section {
            "Edit" => vec![
                ("Undo", M::Undo),
                ("Redo", M::Redo),
                ("Select tool", M::Mode(false)),
                ("Pan tool", M::Mode(true)),
                ("Keyboard shortcuts…", M::ShortcutOpen),
            ],
            "Selection" => vec![
                ("Set In point", M::SetIn),
                ("Set Out point", M::SetOut),
                ("Clear In/Out", M::ClearRange),
                ("Timeline actions", M::Show(P::Chooser)),
            ],
            "View" => vec![
                ("Toggle fullscreen viewer", M::ViewerFullscreen),
                ("Tools inspector", M::Show(P::Tools)),
                ("Export inspector", M::Show(P::Export)),
                ("Performance settings", M::Performance(Perf::Open)),
            ],
            "Go" => vec![
                ("Media browser", M::Rail(0)),
                ("Captions", M::Rail(2)),
                ("Focus", M::Rail(3)),
                ("Audio", M::Rail(6)),
                ("Record setup", M::Show(P::Record)),
            ],
            _ => vec![],
        };
        if section == "Commands" {
            let rows = SHORTCUTS.iter().flat_map(|(_, rows)| rows.iter())
                .filter(|row| e.shortcuts.contains_key(row.0) || row.0 == "save-as");
            list = list.push(hint("↑ / ↓ choose · Enter runs · Esc closes"));
            if let Some(row) = rows.clone().nth(e.command_index) {
                let action = e.command_by_id(row.0).filter(|m| e.command_enabled(m));
                list = list.push(hint(format!("{} of {}", e.command_index+1, rows.count())))
                    .push(container(button(text(row.3)).width(Fill).height(44)
                        .on_press_maybe(action.clone().map(|m| M::MenuCommand(Box::new(m)))))
                        .padding(4).style(|t| container::Style::default().border(
                            Border::default().rounded(9).width(2).color(tone(t,CYAN)))))
                    .push(hint(if action.is_some() { row.4 } else { "Unavailable in the current selection" }));
            }
        }
        for (label, command) in actions {
            let enabled = e.command_enabled(&command);
            let item: El<'static> = if enabled {
                pill(label, M::MenuCommand(Box::new(command)), 1).width(Fill).into()
            } else {
                container(hint(if matches!(command, M::Documentation) {
                    "Documentation · coming soon".to_owned()
                } else { format!("{label} · unavailable") }))
                    .padding([9, 12]).width(Fill).style(quiet).into()
            };
            list = list.push(item);
        }
        list.into()
    } else {
        let save_as = if matches!(e.shortcut_action(
            iced::keyboard::Key::Character("s".into()),
            iced::keyboard::Modifiers::COMMAND | iced::keyboard::Modifiers::SHIFT,
        ), Some(M::SaveAs)) {
            if cfg!(target_os = "macos") { "Cmd+Shift+S" } else { "Ctrl+Shift+S" }
        } else { "" };
        let mut auto_save = w::toggler(e.auto_save).size(16);
        if !e.auto_save_pending {
            auto_save = auto_save.on_toggle(|_| M::AutoSaveToggle);
        }
        let mut auto_save_row = button(row![
            text("Auto Save").size(13).width(Fill),
            text(if e.auto_save { "On" } else { "Off" }).size(12),
            auto_save,
        ].spacing(8).align_y(Center)).padding([8, 10]).width(Fill)
            .style(|theme, status| style(theme, 0, status));
        if !e.auto_save_pending { auto_save_row = auto_save_row.on_press(M::AutoSaveToggle); }
        let mut entries = column![
            menu_item("New project", shortcut("new"), M::Intent(Intent::New), !e.busy),
            menu_item("Open project…", shortcut("open"), M::Intent(Intent::Open), !e.busy),
            button(row![text("Open Recent").size(13).width(Fill), text("›").size(13)])
                .padding([7, 10]).width(Fill).style(|theme, status| style(theme, 0, status))
                .on_press(M::Menu("Recent")),
            w::horizontal_rule(1),
            menu_item("Save", shortcut("save"), M::Save, !e.busy),
            menu_item("Save As…", save_as.into(), M::SaveAs, !e.busy),
            // CC-36 / CC-51: Preserve the existing portable-project action.
            menu_item("Create portable project…", String::new(), M::Portable,
                !e.busy && e.session.project.is_some()),
            auto_save_row,
            w::horizontal_rule(1),
            menu_item("Import media…", shortcut("import"), M::Import(None), !e.busy),
            menu_item("Upload Video…", String::new(), M::Upload("video"), !e.busy),
            menu_item("Upload Sound File…", String::new(), M::Upload("audio"), !e.busy),
            menu_item("Upload Image…", String::new(), M::Upload("image"), !e.busy),
            w::horizontal_rule(1),
            menu_item("Keyboard shortcuts…", String::new(), M::ShortcutOpen, !e.busy),
            menu_item("Settings", shortcut("settings"), M::Performance(Perf::Open), !e.perf.saving),
            w::horizontal_rule(1),
            menu_item("Quit", shortcut("quit"), M::Intent(Intent::Quit), !e.busy),
        ].spacing(2);
        if e.auto_save_pending { entries = entries.push(hint("Updating editor preferences…")); }
        if e.auto_save_failed { entries = entries.push(hint("Auto Save paused after a save failure. Use Save to retry.")); }
        if !e.auto_save_error.is_empty() { entries = entries.push(hint(e.auto_save_error.clone())); }
        entries.into()
    };
    let project_dialog = e.relink.is_some()
        || e.portable
        || e.portable_review.is_some()
        || e.dependency_issues.is_some();
    let modal = e.recorder.challenge.is_some() || e.report_open || e.confirm.is_some() || project_dialog || e.menu == Some("Shortcuts");
    let outer = if modal {
        8.
    } else {
        x.min((size.width - 338.).max(6.))
    };
    let top = if modal { 8. } else { y.min(size.height * 0.27) };
    // CC-49 / CC-55. The report card uses the full window's post-zoom
    // dimensions, including the top bar, and scrolls without resizing when
    // its labels accordion opens. Other dialogs keep their existing sizing.
    let w = (size.width - outer - 8.).max(1.).min(if e.report_open {
        window_size.width * if e.help_draft.is_some() { 0.94 } else { 0.80 }
    } else if e.recorder.challenge.is_some() {
        440.
    } else if project_dialog {
        720.
    } else if modal {
        378.
    } else if e.menu == Some("Versions") {
        680.
    } else if e.menu == Some("Recent") {
        362.
    } else {
        330.
    });
    let room = (size.height - top - 8.).max(1.);
    let height = if e.report_open {
        iced::Length::Fixed((window_size.height * if e.help_draft.is_some() { 0.90 } else { 0.66 }).min(room))
    } else {
        iced::Shrink
    };
    let flyout = !modal && (e.file || matches!(e.menu, Some("Help" | "Versions" | "Recent")));
    let recent = flyout && e.menu == Some("Recent");
    let body = container(menu)
        .padding(if recent {
            7
        } else if flyout {
            5
        } else {
            18
        })
        .width(Fill);
    // Each pane scrolls independently. The report stays anchored during table navigation.
    let body: El<'_> = if e.report_open && e.help_draft.is_some() {
        body.height(Fill).into()
    } else {
        scroll_area(body).id(scrollable::Id::new("shortcut-menu")).height(height).into()
    };
    let card = container(body)
        .width(w)
        .height(height)
        .max_height(room)
        .clip(modal)
        .style(move |theme| {
            if recent {
                return container::Style {
                    text_color: Some(Color::BLACK),
                    background: Some(iced::color!(0xcccccc).into()),
                    border: Border::default().rounded(10).width(1).color(iced::color!(0xaaaaaa)),
                    shadow: iced::Shadow {
                        color: Color::BLACK.scale_alpha(0.43),
                        offset: iced::Vector::new(0., 7.),
                        blur_radius: 16.,
                    },
                };
            }
            let mut appearance = panel(theme);
            if flyout { appearance.border = appearance.border.rounded(7.); }
            appearance
        });
    if modal {
        container(modal_card::card(card.into(), 0.98 + 0.02 * e.modal.progress))
            .center_x(Fill)
            .center_y(Fill)
            .into()
    } else if flyout {
        // Consume the dismissing click so it cannot also edit the workspace.
        // Opaque card bounds preserve the menu on disabled rows and separators.
        w::mouse_area(container(opaque(card)).width(Fill).height(Fill)
            .padding(iced::Padding::new(0.).top(top).left(outer)))
            .on_press(M::MenuDismiss)
            .on_right_press(M::MenuDismiss)
            .on_middle_press(M::MenuDismiss)
            .into()
    } else {
        container(card)
            .width(Fill)
            .height(Fill)
            .padding(iced::Padding::new(0.).top(top).left(outer))
            .into()
    }
}
pub(super) const TRACKER_GROW: std::time::Duration = std::time::Duration::from_millis(380);
pub(super) struct Layout {
    outside: f32,
    inset: f32,
    content_w: f32,
    gap: f32,
    pub(super) row_gap: f32,
    rail_w: f32,
    assets_w: f32,
    pub(super) tools_w: f32,
    head: f32,
    pub(super) media_left: f32,
    pub(super) media_limit: f32,
    pub(super) divider_bounds: (f32, f32),
    room: f32,
    t: f32,
    h: f32,
    side: f32,
    pub(super) can_dock_tools: bool,
    tools: bool,
    can_dock_media: bool,
}
pub(super) fn layout(e: &Editor, size: Size) -> Layout {
    // CC-49. The desktop menu sits above the frame. Iced has already
    // converted the monitor scale.
    use creator_contracts::domain::{Rect, Point};
    let profile = [1024., 1600.].partition_point(|w| *w <= e.window_size.width);
    let grid = creator_ui::cc_049::arrange_workspace(
        &Default::default(), Rect { origin: Point { x: 0., y: 0. },
            width: size.width.max(280.), height: (size.height + 32.).max(160.) },
        1., e.divider_drag.filter(|v| *v > 0).or(e.appearance.active.dividers[profile]).or(e.appearance.active.divider).map(f32::from),
    ).expect("finite logical editor bounds");
    let outside = (size.width.min(size.height) * 0.016).clamp(4., 21.).min(grid.header.origin.x);
    let inset = grid.header.origin.x - outside;
    let content_w = grid.header.width;
    let gap = grid.assets.as_ref().unwrap_or(&grid.viewer).origin.x
        - grid.rail.origin.x - grid.rail.width;
    let row_gap = grid.timeline.origin.y - grid.viewer.origin.y - grid.viewer.height;
    let rail_w = grid.rail.width;
    let tools_w = grid.inspector.as_ref().map_or(280., |r| r.width);
    let assets_w = grid.assets.as_ref().map_or(312., |r| {
        let inspector = if e.panel != P::Hidden && grid.inspector.is_some() { tools_w + gap } else { 0. };
        let available = content_w - rail_w - 2. * gap - 320. - inspector;
        (content_w * 0.23).clamp(312., 420.).min(available.max(r.width))
    });
    let head = grid.header.height.max(46.);
    let room = size.height - 2. * grid.header.origin.x - head - 2. * row_gap;
    let divider_bounds = (grid.viewer.origin.y + 244. + row_gap,
        grid.timeline.origin.y + grid.timeline.height - 180.);
    let t = grid.timeline.height.max(180.);
    let mut h = grid.viewer.height.max(244.);
    let can_dock_tools = grid.inspector.is_some();
    // CC-49 / CC-118. Reflow the live chart and its neighbours together.
    // Keep the media dock stable during the animation and during capture.
    let tools_w = if e.panel == P::Action(ACOUSTIC_TRACING,"CC-118") {
        let available = content_w - rail_w - gap;
        let base = if can_dock_tools {
            (content_w * 0.39).clamp(420.,740.).min((available - 320. - gap).max(tools_w))
        } else { available.min(540.) };
        let media = if grid.assets.is_some() && available - base - 2.*gap - assets_w >= 320. {
            assets_w + gap
        } else { 0. };
        let limit = if can_dock_tools { available - gap - media - 320. }
            else { available - if grid.assets.is_some() { assets_w + gap } else { 0. } };
        let grow = e.tracker_opened.map_or(1.33, |instant| {
            let x = (instant.elapsed().as_secs_f32()/TRACKER_GROW.as_secs_f32()).min(1.);
            1. + 0.33*x*x*x*(10. + x*(6.*x - 15.))
        });
        let target = e.tracker_size.unwrap_or(Size::new(base*grow,h*grow));
        let max_width = limit.max(1.);
        let width = target.width.clamp(420_f32.min(max_width), max_width);
        // The right edge stays pinned. Bound both dimensions by the
        // same factor. The taller row pushes the intact timeline below it.
        if target.height > 0. {
            h = (target.height * width / target.width.max(1.)).max(244.);
        }
        width
    } else { tools_w };
    let tools = e.panel != P::Hidden && can_dock_tools;
    let side = if tools { tools_w + gap } else { 0. };
    let media_limit = (content_w * 0.5).min(content_w - rail_w - 2. * gap - side - 320.).max(220.);
    let assets_w = e.browser.resize.filter(|v| *v > 0).or(e.appearance.active.media_widths[profile])
        .or(e.appearance.active.default_media_width)
        .map_or(assets_w, |v| f32::from(v).clamp(220., media_limit));
    let can_dock_media = grid.assets.is_some()
        && content_w - rail_w - gap - side - assets_w - gap >= 320.;

    Layout {
        outside,
        inset,
        content_w,
        gap,
        row_gap,
        rail_w,
        assets_w,
        tools_w,
        head,
        media_left: grid.header.origin.x + rail_w + gap,
        media_limit,
        divider_bounds,
        room,
        t,
        h,
        side,
        can_dock_tools,
        tools,
        can_dock_media,
    }
}

// Input and layout share the same docking decision, including after zoom.
pub fn media_docked(e: &Editor) -> bool {
    let zoom = e.ui_scale() as f32;
    layout(
        e,
        Size::new(e.window_size.width / zoom, (e.window_size.height / zoom - 32.).max(1.)),
    )
    .can_dock_media
}
pub fn show_controls() -> iced::Task<M> {
    iced::Task::batch(["workspace-content", "edit-inspector"].map(|id|
        scrollable::snap_to(scrollable::Id::new(id),scrollable::RelativeOffset::START)))
}

/// Window dimensions here are already in Iced's post-zoom logical units.
/// Reserve panel shares first. The preview owns the exact remaining bounds,
/// including all space released by hidden panels and their gutters.
pub fn workspace(e: &Editor, size: Size) -> El<'_> {
    // CC-47 / CC-49 / CC-51. The thin black File/Help bar owns a fixed
    // region above every workspace view. Fullscreen never hides it, and
    // menus do not overlap or replace editor controls when opened.
    let bar_height = 32.;
    let content_size = Size::new(size.width, (size.height - bar_height).max(1.));
    let content: El<'_> = if let Some(splash) = &e.splash {
        // CC-08 / CC-54. Report completed startup stages, without claiming
        // that the elapsed brand-display timer measures hardware readiness.
        let (prepared, status) = if e.startup_loading {
            let completed = usize::from(e.perf.ready) + usize::from(e.appearance.ready)
                + usize::from(e.shortcuts_ready) + usize::from(!e.auto_save_pending)
                + usize::from(e.perf.ready && e.perf.measuring.is_none());
            let status = if !e.perf.ready { "Preparing hardware and performance settings…" }
                else if !e.appearance.ready { "Loading display preferences…" }
                else if !e.shortcuts_ready { "Loading keyboard shortcuts…" }
                else if e.auto_save_pending { "Loading editor preferences…" }
                else if e.perf.measuring.is_some() { "Measuring performance…" }
                else if e.busy { "Opening project and reading media metadata…" }
                else { "Ready" };
            (completed as f32 / 5., status)
        } else { (1., "Starting…") };
        let progress = (e.elapsed.as_secs_f32() / launch::END.as_secs_f32()).min(prepared);
        splash.layer(content_size, progress, status, e.density, e.appearance.active)
    } else if e.perf.open {
        settings(e, content_size)
    } else if e.viewer.fullscreen {
        viewer(e, content_size.width, content_size.height)
    } else {
        let Layout {
            outside,
            inset,
            content_w,
            gap,
            row_gap,
            rail_w,
            assets_w,
            tools_w,
            head,
            media_left: _, media_limit: _,
            divider_bounds: _,
            room,
            t,
            h,
            side,
            can_dock_tools,
            tools,
            can_dock_media,
        } = layout(e, content_size);
        let media_drawer = !can_dock_media && e.media_drawer;
        let tools_drawer = !can_dock_tools && e.tools_drawer && e.panel != P::Hidden;
        let mut middle = row![rail(e, rail_w, h)].spacing(gap).height(h);
        if can_dock_media {
            let panel = assets(e, assets_w, h, false);
            let grip = w::mouse_area(Space::new(10, Fill))
                .interaction(mouse::Interaction::ResizingHorizontally)
                .on_press(M::MediaResizeStart);
            middle = middle.push(stack![panel, container(grip).align_right(Fill).height(Fill)]);
        }
        let width =
            (content_w - rail_w - gap - side - if can_dock_media { assets_w + gap } else { 0. })
                .max(1.);
        let preview = viewer(e, width, h);
        let enter = |content| modal_card::card(content, if e.modal.reduced || !cfg!(feature="gpu-ui") {
            1.
        } else {0.98+0.02*e.modal.drawer});
        if media_drawer {
            middle = middle.push(
                stack![preview, opaque(enter(assets(e, width.min(312.), h, true)))]
                    .width(width)
                    .height(h),
            );
        } else if tools_drawer {
            middle = middle.push(
                stack![
                    preview,
                    container(opaque(enter(inspector(e, width.min(if e.panel==P::Action(ACOUSTIC_TRACING,"CC-118"){tools_w}else{310.}), h,false))))
                        .align_right(Fill)
                        .height(Fill)
                ]
                .width(width)
                .height(h),
            );
        } else {
            middle = middle.push(preview);
        }
        if tools {
            middle = middle.push(inspector(e, tools_w, h,false));
        }
        // CC-49. A single owned divider, never an edit or a seek.
        let divider = w::mouse_area(container(container(Space::new(52, 3))
                .style(|t| face(tone(t, LINE), LINE, 2., 0.)))
            .center_x(Fill).center_y(row_gap))
            .interaction(mouse::Interaction::ResizingVertically)
            .on_press(M::DividerStart);
        let content = column![
            middle, divider,
            timeline(e, content_w, t, can_dock_media),
        ]
        .width(Fill);
        // At large reading sizes preserve usable controls and accessible lanes.
        // The header stays put while short windows scroll the lower workspace.
        let section: El<'_> = if h + t > room + 0.5
            || tools && e.panel == P::Action(ACOUSTIC_TRACING,"CC-118") {
            scroll_area(content)
                .on_scroll(|viewport|M::TrackerScroll(viewport.absolute_offset().y))
                .id(scrollable::Id::new("workspace-content"))
                .height(Fill)
                .width(Fill)
                .into()
        } else {
            content.into()
        };
        let body = column![
            header(e, head, content_w),
            Space::with_height(row_gap),
            section
        ]
        .width(Fill)
        .height(Fill);
        let shell = container(body)
            .padding(inset)
            .width(Fill)
            .height(Fill)
            .style(|t| {
                surface(
                    t,
                    t.palette().background,
                    iced::color!(0x0d2336),
                    29.,
                    4.,
                    false,
                )
            });
        let frame = container(shell)
            .padding(outside)
            .width(Fill)
            .height(Fill)
            .style(|t| {
                surface(
                    t,
                    blend(iced::color!(0x122943), iced::color!(0x09232d)),
                    DEEP,
                    0.,
                    0.,
                    false,
                )
            });
        frame.into()
    };
    let project_dialog = e.recorder.challenge.is_some() || e.confirm.is_some() || e.relink.is_some() || e.portable
        || e.portable_review.is_some() || e.dependency_issues.is_some() || e.menu == Some("Shortcuts");
    let studio=e.scene.studio && !e.perf.open && !e.report_open && !project_dialog;
    let project_dialog=project_dialog || studio;
    let menu_style = |theme: &Theme, status| button::Style {
        background: None,
        text_color: Color { a: if matches!(status,
            button::Status::Hovered | button::Status::Pressed) { 1. } else { 0.5 }, ..tone(theme, INK) },
        ..button::Style::default()
    };
    let language = e.appearance.active.language as usize;
    let menu_widths = MENU_WIDTHS.get(language).unwrap_or(&MENU_WIDTHS[0]).get_or_init(|| {
        use iced::advanced::text::Paragraph as _;
        ["File", "State Manager", "Help"].map(|key| {
            let label = translate(key);
            let content = label.as_ref();
            let paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(
                iced::advanced::text::Text {
                    content, bounds: Size::new(f32::INFINITY, f32::INFINITY),
                    size: iced::Pixels(MENU_TEXT_SIZE), line_height: Default::default(), font: super::UI_FONT,
                    horizontal_alignment: iced::alignment::Horizontal::Left,
                    vertical_alignment: iced::alignment::Vertical::Top,
                    shaping: if content.is_ascii() { Shaping::Basic } else { Shaping::Advanced },
                    wrapping: iced::advanced::text::Wrapping::None,
                });
            paragraph.min_width().ceil()
        })
    });
    let mut file = button(text("File").size(MENU_TEXT_SIZE))
        .width(menu_widths[0]).height(26).padding([3, 0])
        .style(menu_style);
    let mut help = button(text("Help").size(MENU_TEXT_SIZE))
        .width(menu_widths[2]).height(26).padding([3, 0])
        .style(menu_style);
    let mut versions = button(text("State Manager").size(MENU_TEXT_SIZE))
        .width(menu_widths[1]).height(26).padding([3, 0])
        .style(menu_style);
    if e.splash.is_none() && !e.report_open && !project_dialog && !e.perf.saving {
        file = file.on_press(M::File);
        help = help.on_press(M::Menu("Help"));
        versions = versions.on_press(M::Menu("Versions"));
    }
    let file = w::mouse_area(file).on_enter(M::MenuHover("File"));
    let help = w::mouse_area(help).on_enter(M::MenuHover("Help"));
    let versions = w::mouse_area(versions).on_enter(M::MenuHover("Versions"));
    // CC-32 / CC-51 / CC-55. Preserve File's inset; use 10-pixel menu gaps.
    // Move the widgets themselves so hover/click targets follow the labels.
    let menus = container(row![locate!(e, "file", file), versions, locate!(e, "help", help)].spacing(MENU_GAP).align_y(Center))
        .padding(iced::Padding::new(0.).left(MENU_INSET));
    // CC-47 / CC-50. Keep the clock separate from the committed project name.
    let project_name = e.session.document.as_ref()
        .or_else(|| if e.session.workspace.is_none() { e.session.file.as_ref() } else { None })
        .and_then(|path| path.file_stem())
        .and_then(|name| name.to_str())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or("Untitled Project");
    let title = if e.fullscreen_titlebar.active {
        format!("{project_name}  |  {}", e.fullscreen_titlebar.clock)
    } else {
        project_name.to_owned()
    };
    let mut controls = row![].spacing(0).align_y(Center);
    if e.fullscreen_titlebar.active {
        // CC-47 / CC-50 / CC-55. Fullscreen omits system decorations;
        // these controls invoke the existing native window/guarded Quit routes.
        for (label, command) in [
            ("−", M::TitlebarMinimize),
            ("□", M::TitlebarRestore),
            ("×", M::TitlebarQuit),
        ] {
            // Full-height contiguous targets keep the visible glyph centered
            // inside its actual hit region, including its surrounding space.
            controls = controls.push(button(text(label).size(16)
                    .width(Fill).height(Fill).align_x(Center).align_y(Center))
                .width(36).height(bar_height).padding(0)
                .style(|_, status| button::Style {
                    background: None,
                    text_color: Color { a: if matches!(status,
                        button::Status::Hovered | button::Status::Pressed) { 1. } else { 0.7 }, ..INK },
                    ..button::Style::default()
                }).on_press(command));
        }
    }
    // Mirror the icon and menus on the right so the title stays centered
    // across the entire bar even when native decorations take over.
    let icon_size = 20.;
    let gap = 6.;
    let side_width = icon_size + gap + MENU_INSET + menu_widths.iter().sum::<f32>() + 2. * MENU_GAP;
    let bar = row![art(svg(ICON.clone()).width(icon_size).height(icon_size)), menus,
        container(text(title).size(MENU_TEXT_SIZE).wrapping(w::text::Wrapping::None))
            .center_x(Fill).clip(true),
        container(controls).align_right(side_width),
    ].spacing(gap).align_y(Center).height(bar_height);
    let bar = container(bar).padding([0, 8]).width(Fill).height(bar_height)
        .style(|t| container::Style::default()
            .background(Color::BLACK).color(tone(t, INK)));
    let bar = w::mouse_area(bar).on_press(M::MenuDismiss)
        .on_right_press(M::MenuDismiss).on_middle_press(M::MenuDismiss);
    // CC-54 / CC-55. Anchor menus immediately below their bar buttons.
    // Modal reports/project decisions stay above settings and fullscreen media;
    // the bar remains visible and cannot dispatch edits through a modal.
    // Keep the stack and its background child mounted across open/close so
    // scroll positions, text selections and cached media widgets survive.
    let background = if e.report_open || project_dialog {
        modal_card::inert(content, e.modal.waiting || (e.confirm.is_some() && e.modal.blur.is_none()))
    } else if e.menu == Some("Recent") {
        // Suppress tooltips from the logo and editor behind the open list.
        modal_card::inert(content, true)
    } else { content };
    let mut layers = stack![background];
    if e.report_open || project_dialog {
        // CC-55 / CC-58. Publish the prepared backdrop and card together.
        // If capture times out, an opaque surface keeps live content behind
        // the card and preserves the same widget slot when a blur arrives.
        let backdrop: El<'_> = if let Some(blur) = &e.modal.blur {
            w::image(blur.clone()).width(Fill).height(Fill)
                .content_fit(iced::ContentFit::Fill)
                .filter_method(if e.modal.blur_prepared {
                    w::image::FilterMethod::Nearest
                } else { w::image::FilterMethod::Linear })
                .into()
        } else if e.modal.waiting {
            Space::new(Fill, Fill).into()
        } else if e.confirm.is_some() {
            container(Space::new(Fill, Fill)).width(Fill).height(Fill)
                .style(|_| container::Style::default().background(Color::from_rgba(0.,0.,0.,0.65))).into()
        } else {
            container(Space::new(Fill, Fill)).width(Fill).height(Fill)
                .style(|t| container::Style::default().background(if mono(t) { Color::BLACK } else { DEEP })).into()
        };
        layers = layers.push(backdrop);
        if !e.modal.waiting {
            if studio {
                let card=inspector(e,content_size.width*0.95,content_size.height*0.94,true);
                layers=layers.push(opaque(container(modal_card::card(card,0.98+0.02*e.modal.progress)).center_x(Fill).center_y(Fill)));
            } else {
                layers = layers.push(opaque(prompt(e, content_size, size, 4., 0.)));
            }
        }
    } else if e.file || e.menu.is_some() {
        let menu_x = match e.menu {
            Some("Help") => 34. + MENU_INSET + menu_widths[0] + menu_widths[1] + 2. * MENU_GAP,
            Some("Versions") => 34. + MENU_INSET + menu_widths[0] + MENU_GAP,
            _ => 34. + MENU_INSET,
        };
        layers = layers.push(opaque(prompt(e, content_size, size, 4., menu_x)));
    }
    if !project_dialog && !e.report_open && !e.file && e.menu.is_none() && !e.perf.open
        && let Some((message,ready))=e.scene.render_notice {
        use crate::SceneAction as A;
        let raised=e.scene.notice_hovered;
        let open=if ready {"Open preview"}else{"Open Studio"};
        let inner=container(column![
            text(message).size(16).color(Color::WHITE),
            row![pill(open,M::Scene(A::OpenStudio),2).width(Fill),
                pill("Dismiss",M::Scene(A::DismissRender),1).width(Fill)].spacing(12)
        ].spacing(14)).padding(16).width(Fill).style(|_|container::Style::default()
            .background(iced::color!(0x0a1c2b)).border(Border::default().rounded(14)));
        let rim=container(inner).padding(2).width(Fill).max_width(370).style(move |_|{
            let gradient=gradient::Linear::new(Degrees(120.))
                .add_stop(0.,iced::color!(0xffebc2)).add_stop(0.3,iced::color!(0xff953d))
                .add_stop(0.66,iced::color!(0xff318a)).add_stop(1.,iced::color!(0x9858ff));
            container::Style::default().background(Background::Gradient(gradient.into()))
                .border(Border::default().rounded(16))
                .shadow(iced::Shadow{color:Color::BLACK.scale_alpha(if raised{0.68}else{0.48}),
                    offset:iced::Vector::new(0.,if raised{10.}else{6.}),blur_radius:if raised{30.}else{20.}})
        });
        let toast=w::mouse_area(opaque(rim)).on_enter(M::Scene(A::HoverRender(true))).on_exit(M::Scene(A::HoverRender(false)));
        layers=layers.push(container(toast).padding(22).align_right(Fill).align_bottom(Fill));
    }
    if e.modal.dismissal > 0. && !e.modal.reduced && !e.modal.waiting {
        let fade=e.modal.dismissal;
        layers=layers.push(container(Space::new(Fill,Fill)).style(move |theme|container::Style::default()
            .border(Border::default().rounded(17).width(2).color(tone(theme,CYAN).scale_alpha(0.38*fade)))));
    }
    let content: El<'_> = layers.into();
    let app: El<'_> = column![bar, content].width(Fill).height(Fill).into();
    // CC-50 / CC-54. Background saves use the header status only.
    let file_status: El<'_> = if let Some(name) = &e.opening_project {
        let message = format!("Opening {}…", short(name, 64));
        column![
            vertical_space(),
            container(column![
                text(message).size(11).color(Color::WHITE)
                    .width(Fill).align_x(Center).wrapping(w::text::Wrapping::None),
                modal_card::auto_save_bar(e.modal.reduced),
            ].spacing(3).padding(iced::Padding::new(0.).top(4)))
                .width(Fill).style(|_| container::Style::default().background(Color::BLACK)),
        ].width(Fill).height(Fill).into()
    } else { Space::new(Fill, Fill).into() };
    // CC-55. The guide occupies the last window layer, above all flyouts.
    // The captured crop is independent of clipping in the original menu.
    let mut window = stack![app, file_status].width(Fill).height(Fill);
    if let Some(spot) = &e.spotlight && let Some(frame) = &spot.frame {
        let elapsed = frame.shown.elapsed().as_secs_f32();
        let smooth = |t: f32| { let t = t.clamp(0., 1.); t * t * (3. - 2. * t) };
        let exit = smooth((GUIDE_TIME.as_secs_f32() - elapsed) / 0.25);
        let fade = if e.modal.reduced { 1. } else { smooth(elapsed / 0.10) * exit };
        let wave = if e.modal.reduced { 1. } else {
            0.5 - 0.5 * (elapsed * std::f32::consts::TAU / 0.5).cos()
        };
        let scale = if e.modal.reduced { 1. } else { 1. + 0.15 * wave * fade };
        let b = frame.rect;
        let w = b.width * scale;
        let h = b.height * scale;
        // Reserve the maximum halo radius at window edges. A title-bar
        // command otherwise gets hidden by the top of its own glow.
        let x = b.center_x().clamp(18. + b.width * 0.575,
            (size.width - 18. - b.width * 0.575).max(18. + b.width * 0.575)) - w * 0.5;
        let y = b.center_y().clamp(18. + b.height * 0.575,
            (size.height - 18. - b.height * 0.575).max(18. + b.height * 0.575)) - h * 0.5;
        let place = |left: f32, top: f32| iced::Padding::new(0.).left(left.max(0.)).top(top.max(0.));
        let photo = |handle: &w::image::Handle, w: f32, h: f32, alpha: f32|
            w::image(handle.clone()).width(w).height(h).content_fit(iced::ContentFit::Fill).opacity(alpha);
        if let Some((ready, background)) = &frame.background {
            let opacity = if e.modal.reduced { 1. } else { smooth(ready.elapsed().as_secs_f32() / 0.20) * exit };
            window = window.push(photo(background, size.width, size.height, opacity));
        }
        window = window.push(container(photo(&frame.item, w, h, fade)).padding(place(x, y)));
        let pad = 14. * scale;
        window = window.push(container(photo(&frame.halo, w + pad * 2., h + pad * 2.,
            fade * (0.48 + 0.52 * wave))).padding(place(x - pad, y - pad)));
        if let Some(&(_, _, icon, label, detail)) = SHORTCUTS.iter()
            .flat_map(|(_, rows)| rows.iter()).find(|r| r.0 == spot.id)
        {
            let cw = (size.width - 24.).clamp(1., 315.);
            let right = b.x + b.width * 1.075 + 35.;
            let left = b.x - b.width * 0.075 - cw - 35.;
            let (cx, cy) = if right + cw + 12. <= size.width {
                (right, b.center_y() - 66.)
            } else if left >= 12. {
                (left, b.center_y() - 66.)
            } else {
                (b.center_x() - cw * 0.5, if b.center_y() < size.height * 0.5 {
                    b.y + b.height + 30.
                } else { b.y - 188. })
            };
            let cx = cx.clamp(12., (size.width - cw - 12.).max(12.));
            let cy = cy.clamp(12., (size.height - 175.).max(12.));
            let card = container(column![
                row![glyph(icon).width(20).height(20).opacity(fade),
                    text(label).size(17).color(Color::WHITE.scale_alpha(fade))].align_y(Center).spacing(10),
                text(detail).size(14).color(INK.scale_alpha(fade)),
                text(spot.keys.clone()).size(14).color(CYAN.scale_alpha(fade)),
            ].spacing(9)).padding(17).width(cw).style(move |_| face(
                blend(iced::color!(0x233a66).scale_alpha(fade), iced::color!(0x0c293e).scale_alpha(fade)),
                CYAN.scale_alpha(0.75 * fade), 15., 1.));
            window = window.push(container(card).padding(place(cx, cy)));
        }
    }
    Element::new(MenuKeys { dilation_edit: false, motion: !e.modal.reduced,
        spotlight: e.spotlight.clone(), translation: None, track: None,
        content: window.into(),
        rename_bounds: e.rename_layer.as_ref().map(|r|r.1),
        active: e.file || matches!(e.menu, Some("Help" | "Versions" | "Recent")),
    })
}
