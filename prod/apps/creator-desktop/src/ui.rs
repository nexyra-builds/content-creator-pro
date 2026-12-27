//! CC-47–CC-54 / CC-81. Interactive workspace structure and honest availability states.
//! Timeline navigation operates on the selected container duration, never sample clips.
mod performance_page;
mod export_page;
mod modal_card;
mod settings;
use super::performance::Msg as Perf;
use super::{Editor, Intent, Message as M, Panel as P, icons::glyph, launch};
use iced::widget::{
    self as w, Space, button, canvas, column, container, horizontal_space, opaque, row, scrollable,
    stack, svg, text, text_input, tooltip, vertical_space,
};
use iced::{
    Background, Border, Center, Color, Degrees, Element, Fill, Point, Rectangle, Renderer, Size,
    Theme, gradient, mouse,
};
use settings::settings;
type El<'a> = Element<'a, M>;
// CC-55.01–02. A transient menu owns keyboard input before a previously
// focused editor field can consume it. Keep this wrapper mounted so opening
// and closing a menu does not replace the workspace's widget state tree.
struct MenuKeys<'a> {
    content: El<'a>,
    active: bool,
}
impl iced::advanced::Widget<M, Theme, Renderer> for MenuKeys<'_> {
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
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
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
        if self.active && let iced::Event::Keyboard(event) = &event {
            if let iced::keyboard::Event::KeyPressed { key, modifiers, .. } = event {
                shell.publish(M::KeyPressed(key.clone(), *modifiers));
            }
            return iced::event::Status::Captured;
        }
        self.content.as_widget_mut().on_event(&mut tree.children[0], event, layout, cursor,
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
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, translation)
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
// CC-51 / CC-55. Shape these fixed labels once. Button bounds and flyout
// anchors share the same font size, widths, inset and 10-logical-pixel gaps.
const MENU_INSET: f32 = 10.;
const MENU_GAP: f32 = 10.;
const MENU_TEXT_SIZE: f32 = 12.;
static MENU_WIDTHS: std::sync::LazyLock<[f32; 3]> = std::sync::LazyLock::new(|| {
    use iced::advanced::text::Paragraph as _;
    ["File", "State Manager", "Help"].map(|content| {
        let paragraph = <Renderer as iced::advanced::text::Renderer>::Paragraph::with_text(
            iced::advanced::text::Text {
                content, bounds: Size::new(f32::INFINITY, f32::INFINITY),
                size: iced::Pixels(MENU_TEXT_SIZE), line_height: Default::default(), font: super::UI_FONT,
                horizontal_alignment: iced::alignment::Horizontal::Left,
                vertical_alignment: iced::alignment::Vertical::Top,
                shaping: iced::advanced::text::Shaping::Basic,
                wrapping: iced::advanced::text::Wrapping::None,
            });
        paragraph.min_width().ceil()
    })
});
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
    surface(t, blend(iced::color!(0x12273e), PANEL), LINE, 16., 1., true)
}
fn quiet(t: &Theme) -> container::Style {
    surface(t, iced::color!(0x091b2a), LINE, 10., 1., false)
}
fn hint<'a>(s: impl Into<String>) -> w::Text<'a> {
    text(s.into()).size(12.5).style(|t| text::Style {
        color: Some(tone(t, SUB)),
    })
}
fn title<'a>(s: &'static str) -> w::Text<'a> {
    text(s).size(15).style(|t| text::Style {
        color: Some(tone(t, INK)),
    })
}
/// Preserve button roles in matte mode with outlines and an inset fill.
fn style(t: &Theme, state: u8, s: button::Status) -> button::Style {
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
fn pill(label: &'static str, msg: M, state: u8) -> w::Button<'static, M> {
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
        let state = if e.session.dirty {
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
                        text(if e.session.dirty { "•" } else { "" }).size(13)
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
        if e.session.project.is_some() && !e.busy {
            items = items.push(tool(name, action, false, side));
        } else {
            let icon = (side * 0.60).min(23.);
            items = items.push(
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
                .style(quiet),
            );
        }
    }
    items = items.push(horizontal_space());
    if width < 690. || e.panel == P::Hidden {
        items = items.push(tool("Tools", M::Show(P::Tools), false, side));
    }
    items = items.push(tool(
        "Settings",
        M::Performance(Perf::Open),
        e.perf.open,
        side,
    )).push(tool(
        if e.fullscreen_titlebar.active { "Exit full screen" } else { "Full screen" },
        M::EditorFullscreen,
        false,
        side,
    ));
    items = if narrow {
        items
            .push(tool("Record", M::Show(P::Record), false, side))
            .push(tool("Export", M::Show(P::Export), true, side))
    } else {
        items
            .push(act("Record", "Record", M::Show(P::Record), 1))
            .push(act("Export", "Export", M::Show(P::Export), 2))
    };
    container(items)
        .padding([0., inset])
        .center_y(h)
        .width(Fill)
        .style(panel)
        .into()
}
fn rail(e: &Editor, width: f32, h: f32) -> El<'static> {
    let mut list = w::Column::new().align_x(Center).width(Fill);
    let side = (width - 10.).min(46.).min((h - 16.) / 8.);
    for (i, id) in RAIL.iter().enumerate() {
        if i != 0 {
            list = list.push(vertical_space());
        }
        list = list.push(tool(id, M::Rail(i), i == e.rail, side));
    }
    container(list)
        .width(width)
        .height(Fill)
        .padding([7, 0])
        .style(panel)
        .into()
}
/// CC-35 / CC-51 / CC-84. Never insert fake source clips or duration labels.
fn assets<'a>(e: &'a Editor, width: f32, height: f32, drawer: bool) -> El<'a> {
    // CC-51 / CC-84. Analysis progress, menu actions and inspector changes
    // must not rebuild every media card. Styles read the active theme at draw time.
    let dependencies = (
        e.media_revision,
        std::sync::Arc::as_ptr(&e.session.items),
        e.session.selected,
        e.rail,
        e.library,
        std::sync::Arc::as_ptr(&e.library_cards),
        e.library_note.as_str(),
        e.search.as_str(),
        width.to_bits(),
    );
    let tiles = w::lazy(dependencies, move |_| {
        let mut tiles = w::Column::new().spacing(6).width(Fill);
        if e.library {
            // CC-51.04 / CC-182. Library items came from a revision-checked
            // blocking worker. Search is an in-memory filter, and clicking a
            // source from another project never grants access to its path.
            let needle = e.search.to_lowercase();
            // Preserve first-match selection for repeated source IDs.
            let sources: std::collections::HashMap<_, _> = e.session.items.iter()
                .enumerate().rev().filter_map(|(index, asset)| asset.source_id.map(|id| (id, index)))
                .collect();
            let mut count = 0usize;
            for item in e.library_cards.iter() {
                if !needle.is_empty() && !item.title.to_lowercase().contains(&needle) {
                    continue;
                }
                count += 1;
                let existing = sources.get(&item.source_id);
                let caption = format!("{} · {}{}", item.title, item.state,
                    if item.favorite { " · Favorite" } else { "" });
                let mut card = button(text(caption).size(12))
                    .width(Fill).padding(8).style(|t, status| style(t, 1, status));
                if let Some(&index) = existing { card = card.on_press(M::Select(index)); }
                tiles = tiles.push(card);
            }
            if count == 0 {
                tiles = tiles.push(hint(if e.library_note.is_empty() {
                    "No matching library assets."
                } else { e.library_note.as_str() }));
            }
        } else if e.rail != 0 {
            tiles = tiles.push(hint("Choose a tool in the inspector."));
        } else {
            let filter = e.search.to_lowercase();
            // CC-51.03–04 / CC-49.04. Group the *filtered* indices in
            // complete two-column rows. Only the pages containing the old
            // and new selection need to reconstruct their card widgets.
            // The source revision also invalidates relinked labels and state.
            let mut matches = e.session.items.iter().enumerate().filter_map(|(i, a)| {
                (filter.is_empty() || a.name().to_lowercase().contains(&filter)).then_some(i)
            });
            let mut empty = true;
            loop {
                let indices: Vec<_> = matches.by_ref().take(32).collect();
                if indices.is_empty() {
                    break;
                }
                empty = false;
                let selected = e.session.selected.filter(|i| indices.contains(i));
                let key = (e.media_revision, width.to_bits(), indices, selected);
                // Do not pin a second strong reference in a cached page.
                // That would force the next import to clone every existing asset.
                let items = std::sync::Arc::downgrade(&e.session.items);
                tiles = tiles.push(w::lazy(key, move |(_, _, indices, selection)| {
                    let mut page = w::Column::new().width(Fill).spacing(6);
                    let Some(items) = items.upgrade() else {
                        return page;
                    };
                    for pair in indices.chunks(2) {
                        let mut row = w::Row::new().spacing(5);
                        for &i in pair {
                            let a = &items[i];
                            let label = short(&a.name(), ((width - 61.) / 15.).max(5.) as usize);
                            let selected = *selection == Some(i);
                            let card = button(
                                column![
                                    glyph(if creator_probe::is_still(&a.format) { "Background" } else if a.width > 0 { "Video" } else { "Audio" }),
                                    text(label).size(12),
                                    hint(if creator_probe::is_still(&a.format) { "Still image".into() } else { clock(a.duration_ms) }),
                                    hint(a.unavailable.unwrap_or(if a.inspected {
                                        "Ready"
                                    } else {
                                        "Needs verification"
                                    }))
                                ]
                                .spacing(4),
                            )
                            .width((width - 40.) / 2.)
                            .padding(6)
                            .style(move |t, s| button::Style {
                                border: Border::default().rounded(8).width(1).color(if mono(t) {
                                    if selected { t.palette().text } else { EDGE }
                                } else if selected {
                                    CYAN
                                } else {
                                    LINE
                                }),
                                ..style(t, 1, s)
                            })
                            .on_press(M::Select(i));
                            row = row.push(card);
                        }
                        page = page.push(row);
                    }
                    page
                }));
            }
            if empty {
                let empty = column![
                    glyph("Import").width(25).height(25),
                    text(if filter.is_empty() {
                        "Drop media here"
                    } else {
                        "No matches"
                    })
                    .size(13)
                    .style(|t| text::Style {
                        color: Some(tone(t, INK))
                    }),
                    hint("Video, audio and image files").align_x(Center)
                ]
                .spacing(9)
                .align_x(Center);
                tiles = tiles.push(
                    container(empty)
                        .padding(5)
                        .center_x(Fill)
                        .center_y(128)
                        .style(quiet),
                );
            }
        }
        tiles
    });
    let tabs = row![
        pill("Project", M::Library(false), if e.library { 0 } else { 2 }).width(Fill),
        pill("Library", M::Library(true), if e.library { 2 } else { 0 }).width(Fill)
    ]
    .spacing(2);
    let search = text_input("Search media", &e.search)
        .on_input(M::Search)
        .size(13)
        .padding(9)
        .style(|t, s| text_input::Style {
            background: if mono(t) {
                Color::BLACK
            } else {
                iced::color!(0x081b2b)
            }
            .into(),
            border: Border::default().rounded(18).width(1).color(
                if matches!(s, text_input::Status::Focused) {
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
    let mut heading = row![title(RAIL[e.rail]), horizontal_space()].align_y(Center);
    if drawer {
        heading = heading.push(tool("Close", M::ToggleMedia, false, 26.));
    }
    let compact = height < 344.;
    let tiles: El<'a> = if compact {
        tiles.into()
    } else {
        scroll_area(tiles).height(Fill).into()
    };
    let mut body = column![
        heading,
        search,
        tabs,
        tiles,
        act("Import", "Import", M::Import(None), 2).width(Fill),
        act("Record", "Record", M::Show(P::Record), 1).width(Fill)
    ]
    .spacing(if height < 420. { 7 } else { 10 });
    if e.library && e.session.project.is_some() {
        body = body.push(
            row![
                pill("Refresh library", M::LibraryRefresh(false), 1).width(Fill),
                pill("Add selected", M::LibraryRefresh(true), 1).width(Fill),
            ].spacing(5),
        );
        if !e.library_note.is_empty() {
            body = body.push(hint(e.library_note.clone()));
        }
    }
    if e.session.project.is_some() && e.rail == 0 && !e.library {
        // CC-35.02. Locate uses the selected source; folder search previews
        // every project source without modifying an original reference.
        body = body.push(
            row![
                pill("Locate", M::Locate, 1).width(Fill),
                pill("Relink folder", M::RelinkFolder, 1).width(Fill),
            ]
            .spacing(5),
        );
    }
    let content: El<'a> = if compact {
        scroll_area(body.padding(iced::Padding::new(0.).right(9)))
            .height(Fill)
            .into()
    } else {
        body.into()
    };
    container(content)
        .width(width)
        .height(Fill)
        .padding(11)
        .style(panel)
        .into()
}
fn clock(n: u64) -> String {
    let secs = n / 1000;
    format!("{:02}:{:02}", secs / 60, secs % 60)
}
/// CC-50.01–02, CC-52. Keep the empty viewer's SVG outside the media composition.
fn viewer(e: &Editor, width: f32, height: f32) -> El<'static> {
    if e.recorder.commands.is_some() {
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
    let video = active.filter(|a| a.width > 0 && a.height > 0);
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
        if view.generation == 0 && view.status.is_none() && !view.playing {
            e.perf.result.as_ref()?.cover.as_ref()
        } else {
            None
        }
    });
    let center: El = match (video, handle) {
        (None, _) => art(w::image(WORDMARK.clone())
            .width(inner_width * 0.60)
            .height((inner_width * 0.60 * 156. / 2488.).max(32.))
            .content_fit(iced::ContentFit::Contain)),
        (Some(a), None) => column![
            glyph("Video").width(36).height(36),
            text(short(&a.name(), (inner_width / 13.).min(50.) as usize)).size(15),
            hint(format!("{}   ·   {} × {}", a.format, a.width, a.height))
        ]
        .align_x(Center)
        .spacing(8)
        .into(),
        (Some(_), Some(handle)) => {
            // CC-40.03 / CC-52.03. The upper layer of a Stack clips at the
            // viewport. Expand the inner image symmetrically in logical pixels
            // without copying, resampling or altering the source frame.
            let (zoom, pan) = (view.zoom.max(1.), view.pan);
            let picture = w::image(handle.clone())
                .width(Fill)
                .height(Fill)
                .content_fit(iced::ContentFit::Contain);
            let image: El = if zoom == 1. {
                picture.into()
            } else {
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
                    let pixels = container(
                        w::image(handle.clone())
                            .width(Fill)
                            .height(Fill)
                            .content_fit(iced::ContentFit::Contain),
                    )
                    .padding(iced::Padding {
                        top: -half_y + y,
                        bottom: -half_y - y,
                        left: -half_x + x,
                        right: -half_x - x,
                    })
                    .width(Fill)
                    .height(Fill);
                    stack![Space::new(Fill, Fill), pixels].into()
                })
                .into()
            };
            if e.pan && zoom > 1. {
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
    let status = view.status.or_else(|| {
        selected.map(|a| {
            if let Some(reason) = a.unavailable {
                reason
            } else if !a.inspected {
                "Missing source · Import to reconnect"
            } else if creator_probe::is_still(&a.format) {
                "Image"
            } else if view.playing {
                "Playing"
            } else {
                "Paused"
            }
        })
    });
    if let Some(reason) = status {
        // Keep range feedback in the overlay so setting an endpoint never
        // moves the scrubber beneath the pointer, even in a narrow drawer.
        let detail = if !bounded {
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
    if video.is_some() && handle.is_some() {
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
    // CC-40.02 / CC-52.01–02. Keep the 48 kHz integer clock in the
    // dispatcher. The scrubber is relative to the selection, including the
    // exclusive stop. A narrow viewer wraps controls without losing any.
    let bar: El = if duration > 0 {
        static GLYPHS: std::sync::LazyLock<[svg::Handle; 4]> = std::sync::LazyLock::new(|| {
            let paths = [
                "M5 5V19 M19 5L10 12L19 19Z",
                "M8 5V19M16 5V19",
                "M19 5V19 M5 5L14 12L5 19Z",
                "M3 9H7L12 5V19L7 15H3Z M16 9L22 15M22 9L16 15",
            ];
            paths.map(|d| {
                let icon = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path d="{d}" fill="none" stroke="white" stroke-linecap="round" stroke-linejoin="round" stroke-width="2"/></svg>"#
                );
                svg::Handle::from_memory(icon.into_bytes())
            })
        });
        let transport = |index: usize, name: &'static str, msg: M, on: bool| -> El<'static> {
            let icon = svg(GLYPHS[index].clone())
                .width(17)
                .height(17)
                .style(|t, _| svg::Style {
                    color: Some(tone(t, INK)),
                });
            tooltip(
                button(container(icon).center_x(30).center_y(30))
                    .padding(0)
                    .style(move |t, s| style(t, if on { 2 } else { 0 }, s))
                    .on_press(msg),
                text(name).size(12),
                tooltip::Position::Top,
            )
            .gap(3)
            .padding(7)
            .style(quiet)
            .into()
        };
        let play = if view.playing {
            transport(1, "Pause", M::PlayPause, true)
        } else {
            tool("Play", M::PlayPause, true, 30.)
        };
        let sound = if view.muted {
            transport(3, "Unmute", M::Mute, true)
        } else {
            tool("Volume", M::Mute, false, 30.)
        };
        let steps = row![
            transport(0, "Previous frame", M::Step(-1), false),
            play,
            transport(2, "Next frame", M::Step(1), false),
        ]
        .spacing(2)
        .align_y(Center);
        let range = row![
            pill("In", M::SetIn, if start > 0 { 2 } else { 1 })
                .width(32)
                .height(27),
            pill("Out", M::SetOut, if end < duration { 2 } else { 1 })
                .width(41)
                .height(27),
            pill("All", M::ClearRange, if bounded { 1 } else { 0 })
                .width(34)
                .height(27),
        ]
        .spacing(3)
        .align_y(Center);
        let screen = tool("Full screen", M::ViewerFullscreen, view.fullscreen, 30.);
        // CC-52.01. Keep the scrubber's hit area steady when digits of
        // different widths replace one another during a drag.
        let total = stamp(duration);
        let label = text(format!("{}  /  {total}", stamp(cursor)))
            .size(12)
            .width(156. + 16. * total.len().saturating_sub(9) as f32)
            .wrapping(text::Wrapping::None);
        let seek = w::slider(
            0.0..=(end - start) as f64,
            (cursor - start) as f64,
            move |t| M::Scrub(start.saturating_add(t.round() as i64).min(end)),
        )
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
        if inner_width >= 575. {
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
    } else if active.is_some_and(|a| creator_probe::is_still(&a.format)) {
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
    let inner = column![
        stage,
        container(bar)
            .padding([6, 9])
            .width(Fill)
            .style(|t| surface(t, iced::color!(0x0d2132), LINE, 15., 0., true))
    ]
    .spacing(6);
    container(inner)
        .width(width)
        .height(Fill)
        .padding(inset)
        .style(|t| {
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

/// CC-53, CC-63, CC-78. A single inspector owns the nested navigation stack.
fn inspector(e: &Editor, width: f32, height: f32) -> El<'_> {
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
    match e.panel {
        P::Tools => {
            let d = ((width - 42.) / 5.).min(39.);
            let mut elements = w::Row::new().spacing(0);
            for (name, id) in [
                ("Text", "CC-99"),
                ("Captions", "CC-112"),
                ("Graphic", "CC-95"),
                ("Shape", "CC-99"),
                ("Blur", "CC-191"),
            ] {
                elements = elements.push(tool(name, open(name, id), false, d));
            }
            let mut pos = w::Row::new().spacing(6);
            for s in ["Focus left", "Focus center", "Focus right", "Measure"] {
                pos = pos.push(tool(s, open("Position", "CC-96"), false, d));
            }
            let mut ratios = w::Row::new().spacing(3);
            for s in ["16:9", "9:16", "1:1", "4:5"] {
                ratios = ratios.push(
                    button(container(text(s).size(11)).center_x(Fill))
                        .padding([8, 1])
                        .width(Fill)
                        .style(|t, s| style(t, 1, s))
                        .on_press(open("Aspect", "CC-102")),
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
                .push(hint("Position"))
                .push(pos)
                .push(hint("Aspect"))
                .push(ratios)
                .push(swatch("Background", DEEP, "100%", "CC-101"))
                .push(swatch("Stroke", INK, "0 px", "CC-96"));
        }
        P::Chooser | P::More => {
            // CC-53.03–04. Display the actual selection rather than silently
            // treating an empty range as Whole Video. Times are 48 kHz ticks.
            let scope = if e.session.selected.is_none() {
                "Choose a source before applying an edit".to_owned()
            } else if e.viewer.end > e.viewer.start {
                format!("Selected {}–{} · {:.2} seconds",
                    clock((e.viewer.start.max(0) as u64) / 48),
                    clock((e.viewer.end.max(0) as u64) / 48),
                    (e.viewer.end - e.viewer.start) as f64 / 48_000.)
            } else {
                format!("At playhead · {}", clock((e.viewer.position.max(0) as u64) / 48))
            };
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
                .push(title("Choose an action"))
                .push(hint(scope));
            for (s, id) in actions {
                list = list.push(
                    pill(
                        s,
                        if s == "More" {
                            M::Show(P::More)
                        } else {
                            open(s, id)
                        },
                        1,
                    )
                    .width(Fill),
                );
            }
        }
        P::Record => {
            use crate::recording::Action as A;
            use creator_ipc::capture::{Control as C, Corner, Update};
            let r = &e.recorder;
            let command = |c| M::Record(A::Command(c));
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
                    Update::Preview {width, height, free_mb} => {
                        list = list.push(pill("Start recording", command(C::Start), 2)
                            .width(Fill).on_press_maybe((!pending).then_some(command(C::Start))))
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
                    Update::Live { millis, paused, camera_gap } => {
                        let (label, c) = if *paused { ("Resume", C::Resume) } else { ("Pause", C::Pause) };
                        list = list.push(title(if *paused {"Paused"} else {"Recording"}))
                            .push(text(format!("{:02}:{:02}:{:02}", millis/3600000, millis/60000%60, millis/1000%60)).size(24))
                            .push(pill("Stop and save",command(C::Stop),2).width(Fill)
                                .on_press_maybe((!pending).then_some(command(C::Stop))))
                            .push(end(label,c));
                        if *camera_gap {list=list.push(hint("Webcam disconnected. Screen recording continues."));}
                    }
                    Update::Finalizing => list = list.push(hint("Finishing video and checking audio…")),
                    _ => {}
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
                    }).text_size(12).width(Fill).padding(7)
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
                        let control=w::checkbox(label,checked)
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
                    let mut delay=w::Row::new().spacing(4);
                    for (label,secs) in [("Off",0),("3 s",3),("5 s",5)]{
                        delay=delay.push(pill(label,M::Record(A::Delay(secs)),if r.countdown.unwrap_or(3)==secs{2}else{1}).width(Fill));
                    }
                    list=list.push(delay).push(hint(r.folder.as_ref().map(|p|p.display().to_string())
                        .unwrap_or_else(||"Local working files · HD video included in the project".into())))
                        .push(pill("Change working folder",M::Record(A::Folder),1).width(Fill));
                }
                if !r.scanning{list=list.push(pill("Refresh devices",M::Record(A::Refresh),1).width(Fill));}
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
        P::Action(name, id) => {
            list = list
                .push(title(name))
                .push(hint(format!("{id}  ·  In development")))
                .push(hint("This tool cannot change media in the current build."))
                .push(pill("Back", M::Back, 1));
        }
        P::Hidden => (),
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
    Option<u64>,
    Option<std::sync::Arc<super::performance::View>>,
    creator_analysis::Live,
    // CC-52.02 / .05. The live cursor and playback range in 48 kHz ticks.
    (i64, i64, i64),
);
// CC-49. The timeline is independent of the cursor and of editor controls.
// Keep the immutable snapshots alive so allocator reuse cannot match stale data.
#[derive(Default)]
struct TrackCache {
    dragging: bool,
    geometry: canvas::Cache,
    last: std::cell::RefCell<Option<(Tracks, bool, Color)>>,
}
/// CC-49 / CC-53. Draw empty, labelled lanes without fabricating a sequence.
impl canvas::Program<M> for Tracks {
    type State = TrackCache;

    // CC-40.02 / CC-52.01. Hit-test against the same inset and clock as draw.
    fn update(
        &self, cache: &mut TrackCache, event: canvas::Event, bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<M>) {
        use canvas::event::Status::{Captured, Ignored};
        use mouse::Event::*;
        let canvas::Event::Mouse(event) = event else { return (Ignored, None) };
        let left = (bounds.width * 0.09).clamp(86., 114.);
        let width = (bounds.width - left - 14.).max(1.);
        let start_drag = matches!(event, ButtonPressed(mouse::Button::Left));
        let x = match event {
            ButtonPressed(mouse::Button::Left) => {
                cache.dragging = false;
                let Some(p) = cursor.position_in(bounds) else { return (Ignored, None) };
                if p.x < left - 5. || self.0.unwrap_or(0) == 0 {
                    return (Captured, Some(M::Show(P::Chooser)));
                }
                cache.dragging = true;
                p.x
            }
            CursorMoved { position } if cache.dragging => position.x - bounds.x,
            ButtonReleased(mouse::Button::Left) | CursorLeft if cache.dragging => {
                cache.dragging = false;
                return (Captured, None);
            }
            _ => return (Ignored, None),
        };
        let duration = self.0.unwrap_or(0).saturating_mul(48).min(i64::MAX as u64) as i64;
        let (position, lo, end) = self.3;
        let hi = if end == 0 { duration } else { end };
        if hi <= lo { return (Captured, None); }
        let ratio = f64::from(((x - left) / width).clamp(0., 1.));
        // Select the last visible frame at the right edge, never the exclusive end.
        let raw = ((duration as f64 * ratio) as i64).min(hi - 1);
        let tick = (raw / 800 * 800).max(lo);
        (Captured, (start_drag || tick != position).then_some(M::Scrub(tick)))
    }

    fn draw(
        &self,
        cache: &TrackCache,
        r: &Renderer,
        theme: &Theme,
        b: Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        use std::sync::Arc;
        let dark = mono(theme);
        let ink = theme.palette().text;
        let mut last = cache.last.borrow_mut();
        let unchanged = last.as_ref().is_some_and(|(old, matte, text)| {
            *matte == dark
                && *text == ink
                && self.0 == old.0
                && self.1.as_ref().map(Arc::as_ptr) == old.1.as_ref().map(Arc::as_ptr)
                && self.2.motion.as_ref().map(Arc::as_ptr) == old.2.motion.as_ref().map(Arc::as_ptr)
                && self.2.peaks.as_ref().map(Arc::as_ptr) == old.2.peaks.as_ref().map(Arc::as_ptr)
        });
        if !unchanged {
            *last = Some((self.clone(), dark, ink));
            cache.geometry.clear();
        }
        // Iced invalidates the cached geometry automatically when the canvas resizes.
        let left = (b.width * 0.09).clamp(86., 114.);
        let available = (b.width - left - 14.).max(1.);
        let lanes = cache.geometry.draw(r, b.size(), |f| {
            let mut label = |s: String, x: f32, y: f32, c: Color| {
                f.fill_text(canvas::Text {
                    content: s,
                    position: Point::new(x, y),
                    color: tone(theme, c),
                    // CC-48.05. Canvas labels do not inherit the renderer's font.
                    font: super::UI_FONT,
                    size: 12.5.into(),
                    ..Default::default()
                });
            };
            let rows = [
                ("Graphics", iced::color!(0xc58afe)),
                ("Video", CYAN),
                (
                    if self.1.is_some() || self.2.peaks.is_some() {
                        "Audio"
                    } else {
                        "Voice"
                    },
                    iced::color!(0xf2a688),
                ),
                ("Music", iced::color!(0x87aaff)),
            ];
            let line = (b.height - 32.) / 4.;
            for (i, (name, c)) in rows.into_iter().enumerate() {
                label(name.into(), 12., 32. + line * (i as f32 + 0.5) - 8., c);
            }
            let steps = ((available / 112.).floor().max(1.) as usize)
                .min((self.0.unwrap_or(u64::MAX) / 1000).max(1) as usize);
            for i in 0..=steps {
                let x = left + available * i as f32 / steps as f32;
                if i == 0 || self.0.is_some() {
                    let t = (self.0.unwrap_or(0) as u128 * i as u128 / steps as u128) as u64;
                    let stamp = if self.0.is_some_and(|d| d < 1000) {
                        format!("{t} ms")
                    } else {
                        clock(t)
                    };
                    let label_width = stamp.chars().count() as f32 * 8.6;
                    label(stamp, x.min(b.width - label_width - 2.), 6., SUB);
                }
            }
            // CC-44. Snap the edges once. Subpixel changes in the software
            // canvas clip can otherwise erase narrow peaks at large offsets.
            let mut bar = |x: f32, y: f32, width: f32, height: f32, c: Color| {
                let c = if theme.palette().primary == RED {
                    if c == LINE || c == iced::color!(0x163348) { RED_EDGE }
                    else if c == iced::color!(0x0d394a) { Color::BLACK }
                    else if c == CYAN || c == iced::color!(0xffc96b) { tone(theme, c) }
                    else { RED }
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
            for i in 0..4 {
                bar(
                    0.,
                    32. + i as f32 * line,
                    b.width,
                    1.,
                    iced::color!(0x163348),
                );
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
            // CC-44 / CC-119 / CC-142. All lanes are drawn from the same
            // time-domain bins. These are read-only summaries, never fake edits.
            {
                let report = self.1.as_ref().map(|v| &v.output.report);
                let video = report.and_then(|r| r.video.as_ref());
                let audio = report.and_then(|r| r.audio.as_ref());
                let w = available / creator_analysis::BINS as f32;
                if let Some(motion) = video
                    .map(|v| v.motion.as_slice())
                    .or(self.2.motion.as_deref())
                {
                    let top = 32. + line * 1.15;
                    bar(left, top, available, line * 0.70, iced::color!(0x0d394a));
                    for (i, &diff) in motion.iter().enumerate().filter(|(_, v)| **v > 0.) {
                        let hh = (diff.sqrt() * line * 0.62).max(2.);
                        let step = available / (self.0.unwrap_or_default() as f32 * 0.004).max(1.);
                        let width = (step * 0.86).max(w).min(available - i as f32 * w);
                        bar(
                            left + i as f32 * w,
                            top + line * 0.67 - hh,
                            width.max(1.),
                            hh,
                            iced::color!(0x26b7c3),
                        );
                    }
                    for &mark in video.map(|v| v.markers.as_slice()).unwrap_or_default() {
                        bar(
                            left + mark as f32 * w,
                            top - 3.,
                            2.,
                            line * 0.7 + 6.,
                            iced::color!(0xffc96b),
                        );
                    }
                }
                if let Some(peaks) = audio
                    .map(|a| a.peaks.as_slice())
                    .or(self.2.peaks.as_deref())
                {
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
        let mut cursor = canvas::Frame::new(r, b.size());
        let (position, start, end) = self.3;
        let duration = (self.0.unwrap_or(0) as f64 * 48.).max(1.);
        let x = |ticks: i64| left + available * (ticks as f64 / duration).clamp(0., 1.) as f32;
        if start > 0 || end > 0 && (end as f64) < duration {
            let from = x(start);
            let to = if end == 0 { left + available } else { x(end) };
            let color = tone(theme, iced::color!(0xffc96b));
            cursor.fill_rectangle(
                Point::new(from, 29.),
                Size::new((to - from).max(1.), 3.),
                color,
            );
            for edge in [from, to] {
                cursor.fill_rectangle(Point::new(edge.round(), 23.), Size::new(2., 12.), color);
            }
        }
        let at = x(position).round();
        let color = tone(theme, CYAN);
        cursor.fill_rectangle(Point::new(at, 26.), Size::new(1.5, b.height - 26.), color);
        cursor.fill_rectangle(Point::new(at - 4., 22.), Size::new(9., 6.), color);
        vec![lanes, cursor.into_geometry()]
    }
}
fn timeline(e: &Editor, width: f32, h: f32) -> El<'static> {
    let msg = M::Show(P::Chooser);
    let side = ((h - 66.) / 5.).clamp(21., 32.);
    let rail = column![
        tool("Select", msg.clone(), true, side),
        tool("Snap", open("Snap", "CC-81"), false, side),
        tool("Split", open("Split", "CC-82"), false, side),
        tool("Measure", msg.clone(), false, side),
        tool("Link", open("Link", "CC-86"), false, side)
    ]
    .spacing(2);

    let area = w::mouse_area(
        w::Canvas::new(Tracks(
            loaded(e).map(|a| a.duration_ms),
            e.perf.result.clone(),
            e.perf.live.clone(),
            (e.viewer.position, e.viewer.start, e.viewer.end),
        ))
        .width(Fill)
        .height(Fill),
    )
    .interaction(mouse::Interaction::Pointer);
    // CC-49 / CC-53 / CC-54. Keep the timeline stable while a job changes
    // state. Show its controls here without reserving a permanent footer.
    let progress = e.perf.status();
    let status = if e.busy && e.file_navigation {
        if e.history.loading { "Reading project history…" } else { "Saving project…" }
    } else if e.busy {
        "Waiting for local file operation…"
    } else {
        progress.as_deref().unwrap_or(e.info.as_str())
    };
    let action = if e.busy {
        Some(("Stop", M::Cancel))
    } else if progress.is_some() {
        Some(("Stop", M::Performance(Perf::Stop)))
    } else if e.perf.failed {
        Some(("Retry", M::Performance(Perf::Retry)))
    } else {
        None
    };
    let cleanup = loaded(e).and_then(|asset| {
        let stream = asset.streams.iter().find(|s| s.kind == "audio")?;
        let id = asset.source_id.or_else(|| asset.identity.map(|pair| pair.0))?;
        Some(e.session.trade_show.get(&id) == Some(&stream.index))
    });
    let compact = width < if cleanup.is_some() { 710. } else { 520. };
    let mut head = row![title("Timeline")]
        .spacing(if compact { 6. } else { 14. })
        .align_y(Center);
    let mut notice = None;
    if !status.is_empty() {
        // Short windows and large reading sizes keep a full-width notice
        // inside the panel. A tooltip retains the complete message.
        let available = if compact {
            width - 30.
        } else {
            width - 252. - if cleanup.is_some() { 195. } else { 0. } - if action.is_some() { 86. } else { 0. }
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
        let message = tooltip(
            hint(label).height(19).wrapping(text::Wrapping::None),
            container(text(detail).size(12)).max_width((width - 44.).min(520.)),
            tooltip::Position::Top,
        )
        .style(quiet);
        if compact {
            notice = Some(message);
        } else {
            head = head.push(message);
        }
    } else if width >= 624. {
        head = head.push(hint(if loaded(e).is_some_and(|asset| asset.duration_ms > 0) {
            "Click or drag to scrub"
        } else {
            "Click the timeline to choose an action"
        }));
    }
    head = head.push(horizontal_space());
    if let Some(enabled) = cleanup {
        let label = if width < 520. { "Trade show" } else { "Trade show · 100% mix" };
        let mut toggle = w::checkbox(label, enabled).size(16).text_size(13);
        if !e.busy && !e.project_processing() {
            toggle = toggle.on_toggle(|_| M::TradeShow);
        }
        head = head.push(tooltip(toggle, container(text(
            "Full-strength speech cleanup on the selected source. Separate music and effects are preserved. Sound already mixed with speech may change."
        ).size(12)).max_width(305), tooltip::Position::Top).style(quiet));
    }
    if let Some((label, message)) = action {
        head = head.push(pill(label, message, 1).width(72).height(30));
    }
    let head = head.push(act("More", "Actions", msg, 1).height(30));
    let head = column![head].push_maybe(notice).spacing(2);
    container(
        column![
            head,
            row![
                container(rail).center_y(Fill).padding([0, 5]).style(quiet),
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
        if enabled { item = item.on_press(M::MenuCommand(Box::new(command))); }
        item.into()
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
        let content_height = ((window_size.height * 0.66)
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
        // CC-55. Keep field state stable while editing. Pending and success
        // deliberately replace the form; an error returns the preserved draft.
        let dropdown: El<'a> = w::pick_list(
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
                .size(13).padding(9).width(Fill);
            let search_box = if e.report_busy { search_box } else {
                search_box.on_input(M::ReportLabelSearch)
            };
            labels_view = labels_view.push(search_box);
            let mut options = column![].spacing(4);
            let mut displayed = 0;
            for label in e.report_labels.iter() {
                if !query.is_empty() && !label.name.to_lowercase().contains(&query)
                    && !label.description.as_deref().unwrap_or("").to_lowercase().contains(&query)
                { continue; }
                let required = label.name == primary_label;
                let checked = required || e.report_selected_extra_labels.contains(&label.name);
                let mut choice = w::checkbox(label.name.clone(), checked).text_size(13);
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
                    text("●").size(18).style(move |_| text::Style { color: Some(dot_color) }),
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
            .size(14).padding(10).width(Fill);
        let title_field = if !editing { title_field } else {
            title_field.on_input(M::ReportTitle)
        };
        let detail_field = w::text_editor(&e.report_details)
            .placeholder("Describe what happened, or what you would like CC Pro to do…")
            .size(13).height(140).padding(10);
        let detail_field = if !editing { detail_field } else {
            detail_field.on_action(M::ReportDetails)
        };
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
    } else if let Some(issues) = &e.dependency_issues {
        let mut rows = column![title("Portable dependencies need attention")].spacing(10);
        for issue in issues.iter() {
            rows = rows.push(hint(issue.clone()));
        }
        rows.push(hint("Resolve these items and create the snapshot again."))
            .push(pill("Close", M::Cancel, 1))
            .into()
    } else if let Some(review) = &e.portable_review {
        let mut rows = column![
            title("Locate required originals"),
            hint("This snapshot needs the original files listed below before it can be reopened."),
        ]
        .spacing(10);
        for issue in &review.issues {
            rows = rows.push(hint(issue.clone()));
        }
        if !e.info.is_empty() {
            rows = rows.push(hint(e.info.clone()));
        }
        rows.push(hint("Choose the originals together, or add them in several selections. Each file is checked by content."))
            .push(row![
                pill("Cancel", M::Cancel, 1),
                pill("Choose originals", M::ResolvePortable, 2).width(160),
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
        ].spacing(8);
        for (name, label) in [
            ("new", "New project"), ("open", "Open project"),
            ("save", "Save"), ("import", "Import media"),
            ("undo", "Undo"), ("redo", "Redo"),
            ("settings", "Settings"), ("quit", "Quit"),
        ] {
            let value = e.shortcut_draft.get(name).cloned().unwrap_or_default();
            let control = text_input("Ctrl+Key", &value)
                .on_input(move |text| M::ShortcutEdit(name, text))
                .size(13).padding(7).width(156);
            list = list.push(row![text(label).size(12).width(Fill), control]
                .align_y(Center).spacing(8));
        }
        if !e.info.is_empty() { list = list.push(hint(e.info.clone())); }
        list.push(row![
            pill("Cancel", M::Menu("Shortcuts"), 0),
            pill("Defaults", M::ShortcutDefaults, 1),
            pill("Save", M::ShortcutApply, 2)
        ].spacing(8)).into()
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
            menu_item("Documentation", "F1".into(), M::Documentation, documentation),
            menu_item("Report a bug or request a feature…", String::new(), M::ReportOpen,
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
        for (label, command) in actions {
            let enabled = match (&command, section) {
                // CC-55: File work may continue, but a queued Quit must finish
                // before another report can start.
                (M::ReportOpen, _) => !matches!(e.after_save, Some(Intent::Quit)),
                (M::Documentation, _) => option_env!("NEXYRA_DOCS_URL")
                    .is_some_and(|url| url.starts_with("https://") && url.len() <= 2048
                        && !url.chars().any(char::is_whitespace)),
                (M::Undo | M::Redo, _) => e.session.project.is_some() && !e.busy,
                (M::SetIn | M::SetOut | M::ClearRange, _) => e.session.selected.is_some(),
                (M::ViewerFullscreen, _) => e.session.selected.is_some(),
                _ => !e.busy,
            };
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
            menu_item("Settings", shortcut("settings"), M::Performance(Perf::Open), !e.perf.saving),
            w::horizontal_rule(1),
            menu_item("Quit", shortcut("quit"), M::Intent(Intent::Quit), !e.busy),
        ].spacing(2);
        if e.auto_save_pending { entries = entries.push(hint("Updating Auto Save preference…")); }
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
        window_size.width * 0.80
    } else if e.recorder.challenge.is_some() {
        440.
    } else if project_dialog {
        720.
    } else if modal {
        378.
    } else if e.menu == Some("Versions") {
        680.
    } else {
        330.
    });
    let room = (size.height - top - 8.).max(1.);
    let height = if e.report_open {
        iced::Length::Fixed((window_size.height * 0.66).min(room))
    } else {
        iced::Shrink
    };
    let flyout = !modal && (e.file || matches!(e.menu, Some("Help" | "Versions")));
    let card = container(scroll_area(container(menu).padding(if flyout { 5 } else { 18 }).width(Fill)).height(height))
        .width(w)
        .height(height)
        .max_height(room)
        .clip(modal)
        .style(move |theme| {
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
struct Layout {
    outside: f32,
    inset: f32,
    content_w: f32,
    gap: f32,
    row_gap: f32,
    rail_w: f32,
    assets_w: f32,
    tools_w: f32,
    head: f32,
    foot: f32,
    room: f32,
    t: f32,
    h: f32,
    side: f32,
    can_dock_tools: bool,
    tools: bool,
    can_dock_media: bool,
}
fn layout(e: &Editor, size: Size) -> Layout {
    let short_axis = size.width.min(size.height);
    let outside = (short_axis * 0.016).clamp(4., 21.);
    let inset = (short_axis * 0.018).clamp(5., 23.);
    let content_w = (size.width - 2. * (outside + inset)).max(1.);
    let content_h = (size.height - 2. * (outside + inset)).max(1.);
    let gap = (content_w * 0.01).clamp(6., 18.);
    let row_gap = (content_h * 0.016).clamp(6., 17.);
    let rail_w = (content_w * 0.041).clamp(43., 72.);
    let assets_w = (content_w * 0.147).clamp(182., 290.);
    let tools_w = (content_w * 0.188).clamp(224., 346.);
    let head = (content_h * 0.082).clamp(46., 76.);
    let foot = (content_h * 0.036).clamp(25., 34.);
    let room = content_h - head - foot - 2. * row_gap;
    let t = (content_h * 0.315).min(room - 260.).max(180.);
    let h = (room - t).max(244.);
    let can_dock_tools = content_w >= 690.;
    let tools = e.panel != P::Hidden && can_dock_tools;
    let side = if tools { tools_w + gap } else { 0. };
    let can_dock_media = content_w - rail_w - gap - side - assets_w - gap >= 374.;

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
        foot,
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
    scrollable::snap_to(
        scrollable::Id::new("workspace-content"),
        scrollable::RelativeOffset::START,
    )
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
            foot,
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
            middle = middle.push(assets(e, assets_w, h, false));
        }
        let width =
            (content_w - rail_w - gap - side - if can_dock_media { assets_w + gap } else { 0. })
                .max(1.);
        let preview = viewer(e, width, h);
        if media_drawer {
            middle = middle.push(
                stack![preview, opaque(assets(e, width.min(280.), h, true))]
                    .width(width)
                    .height(h),
            );
        } else if tools_drawer {
            middle = middle.push(
                stack![
                    preview,
                    container(opaque(inspector(e, width.min(310.), h)))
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
            middle = middle.push(inspector(e, tools_w, h));
        }
        // CC-49. Give the timeline exactly the former status row.
        // The viewer, gaps and short-window scroll threshold stay unchanged.
        let content = column![
            middle,
            Space::with_height(row_gap),
            timeline(e, content_w, t + foot)
        ]
        .width(Fill);
        // At large reading sizes preserve usable controls and accessible lanes.
        // The header stays put while short windows scroll the lower workspace.
        let section: El<'_> = if h + t > room + 0.5 {
            scroll_area(content)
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
                    iced::color!(0x071521),
                    iced::color!(0x0d2336),
                    22.,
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
    let menu_style = |theme: &Theme, status| button::Style {
        background: None,
        text_color: Color { a: if matches!(status,
            button::Status::Hovered | button::Status::Pressed) { 1. } else { 0.5 }, ..tone(theme, INK) },
        ..button::Style::default()
    };
    let mut file = button(text("File").size(MENU_TEXT_SIZE))
        .width(MENU_WIDTHS[0]).height(26).padding([3, 0])
        .style(menu_style);
    let mut help = button(text("Help").size(MENU_TEXT_SIZE))
        .width(MENU_WIDTHS[2]).height(26).padding([3, 0])
        .style(menu_style);
    let mut versions = button(text("State Manager").size(MENU_TEXT_SIZE))
        .width(MENU_WIDTHS[1]).height(26).padding([3, 0])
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
    let menus = container(row![file, versions, help].spacing(MENU_GAP).align_y(Center))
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
    let side_width = icon_size + gap + MENU_INSET + MENU_WIDTHS.iter().sum::<f32>() + 2. * MENU_GAP;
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
        modal_card::inert(content, e.modal.waiting)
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
        } else {
            container(Space::new(Fill, Fill)).width(Fill).height(Fill)
                .style(|t| container::Style::default().background(if mono(t) { Color::BLACK } else { DEEP })).into()
        };
        layers = layers.push(backdrop);
        if !e.modal.waiting {
            layers = layers.push(opaque(prompt(e, content_size, size, 4., 0.)));
        }
    } else if e.file || e.menu.is_some() {
        let menu_x = match e.menu {
            Some("Help") => 34. + MENU_INSET + MENU_WIDTHS[0] + MENU_WIDTHS[1] + 2. * MENU_GAP,
            Some("Versions") => 34. + MENU_INSET + MENU_WIDTHS[0] + MENU_GAP,
            _ => 34. + MENU_INSET,
        };
        layers = layers.push(opaque(prompt(e, content_size, size, 4., menu_x)));
    }
    let content: El<'_> = layers.into();
    let app: El<'_> = column![bar, content].width(Fill).height(Fill).into();
    // CC-32 / CC-54 / CC-58. Overlay the status rather than changing the
    // workspace's height during a save. The empty stable slot preserves focus.
    let auto_save: El<'_> = if e.auto_save_in_flight {
        let name = e.session.document.as_ref().and_then(|path| path.file_name())
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Untitled project.ccpro".into());
        column![
            vertical_space(),
            container(column![
                text(format!("Auto saving to {name}")).size(11).color(Color::WHITE)
                    .width(Fill).align_x(Center).wrapping(w::text::Wrapping::None),
                modal_card::auto_save_bar(e.modal.reduced),
            ].spacing(3).padding(iced::Padding::new(0.).top(4)))
                .width(Fill).style(|_| container::Style::default().background(Color::BLACK)),
        ].width(Fill).height(Fill).into()
    } else { Space::new(Fill, Fill).into() };
    Element::new(MenuKeys {
        content: stack![app, auto_save].width(Fill).height(Fill).into(),
        active: e.file || matches!(e.menu, Some("Help" | "Versions")),
    })
}
