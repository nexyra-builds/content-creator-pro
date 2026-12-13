//! CC-49 / CC-56. Shared settings navigation. The tab strip and action row stay accessible
//! when the content is taller than the available logical viewport.
use super::performance_page::performance_page;
use super::*;
use crate::accessibility::{Action, Ink};
use iced::widget::column;

pub(super) fn settings(e: &Editor, size: Size) -> El<'_> {
    let display = &e.appearance;
    let first = e.perf.config.as_ref().is_some_and(|c| c.setup_pending);
    let reading = display.editing;
    let margin = (size.width * 0.032).clamp(10., 48.);
    let width = (size.width - 2. * margin).clamp(1., 1640.);
    let page_width = (width - 12.).max(1.);
    let compact = width < 624.;
    let top = (size.height * 0.091).clamp(48., 78.);
    let gap = (size.height * 0.016).clamp(7., 18.);
    let content_height = (size.height - top - gap * 3. - 41.).max(1.);
    let mut header = row![art((top * 0.59).clamp(28., 45.))]
        .spacing(if compact { 6. } else { 12. })
        .align_y(Center)
        .height(top);
    if width >= 746. {
        header = header.push(
            svg(WORDMARK.clone())
                .width((width * 0.31).min(415.))
                .height(top * 0.5)
                .content_fit(iced::ContentFit::Contain),
        );
    }
    header = header.push(horizontal_space());
    if width >= 540. {
        header = header.push(glyph("Settings")).push(hint(if first {
            "First setup"
        } else {
            "Settings"
        }));
    }
    let tab = |name, access| {
        pill(
            name,
            M::Appearance(Action::Tab(access)),
            if reading == access { 2 } else { 0 },
        )
        .width(Fill)
        .height(34)
    };
    let performance = if !reading
        || !e
            .perf
            .config
            .as_ref()
            .is_some_and(|c| c.settings != e.perf.draft)
    {
        "Performance"
    } else {
        "Performance •"
    };
    let accessibility_label = if !reading && display.active != display.draft {
        "Accessibility •"
    } else {
        "Accessibility"
    };
    let strip = container(row![tab(performance, false), tab(accessibility_label, true)].spacing(3))
        .style(quiet)
        .padding(3)
        .width((width - 54.).clamp(1., 299.));
    header = header.push(strip);
    let page = if reading {
        accessibility(e, page_width)
    } else {
        performance_page(e, page_width, content_height)
    };
    let note = if reading { &display.note } else { &e.perf.note };
    let mut content = column![page].width(page_width).spacing(gap);
    if !note.is_empty() {
        content = content.push(text(note.clone()).size(13).style(|t| text::Style {
            color: Some(tone(t, iced::color!(0xffc96b))),
        }));
    }
    let pages = scroll_area(content.padding(iced::Padding::new(0.).bottom(gap)))
        .id(scrollable::Id::new("settings-content"))
        .width(Fill)
        .height(Fill);
    let mut footer = row![
        pill(
            "Defaults",
            if reading {
                M::Appearance(Action::Defaults)
            } else {
                M::Performance(Perf::Defaults)
            },
            0
        )
        .width(if compact { 76 } else { 100 })
        .height(38)
    ]
    .spacing(if compact { 5 } else { 11 })
    .align_y(Center);
    if !reading {
        footer = footer.push(
            pill(
                if compact { "Detect" } else { "Detect again" },
                M::Performance(Perf::Refresh),
                1,
            )
            .width(if compact { 68 } else { 124 })
            .height(38),
        );
    }
    let cancel = if reading || !first {
        "Cancel"
    } else if compact {
        "Skip"
    } else {
        "Skip for now"
    };
    let saving = if reading {
        display.saving
    } else {
        e.perf.saving
    };
    let apply = if saving {
        "Saving…"
    } else if compact {
        "Apply"
    } else if first && !reading {
        "Apply and continue"
    } else {
        "Apply changes"
    };
    footer = footer
        .push(horizontal_space())
        .push(
            pill(
                cancel,
                if reading {
                    M::Appearance(Action::Cancel)
                } else {
                    M::Performance(Perf::Close)
                },
                1,
            )
            .width(if compact { 73 } else { 128 })
            .height(39),
        )
        .push(
            pill(
                apply,
                if reading {
                    M::Appearance(Action::Apply)
                } else {
                    M::Performance(Perf::Apply)
                },
                2,
            )
            .width(if compact { 83 } else { 189 })
            .height(39),
        );
    container(
        column![header, pages, footer]
            .width(width)
            .spacing(gap)
            .padding(iced::Padding::new(0.).bottom(gap))
            .height(Fill),
    )
    .center_x(Fill)
    .height(Fill)
    .style(|t| {
        surface(
            t,
            blend(iced::color!(0x102a41), iced::color!(0x071521)),
            DEEP,
            0.,
            0.,
            false,
        )
    })
    .into()
}

/// Preview the draft in place. The slider and its hit area remain stationary
/// while dragging. Apply changes the native scale for all screens together.
fn accessibility(e: &Editor, width: f32) -> El<'static> {
    if !e.appearance.ready {
        return hint("Loading display settings…").into();
    }
    let prefs = e.appearance.draft;
    let large = width >= 828.;
    let gap = (width * 0.018).clamp(12., 25.);
    let pad = (width * 0.021).clamp(14., 26.);
    let card = if large { (width - gap) * 0.5 } else { width };
    let inside = card - 2. * pad;
    let percent = prefs.font_percent;
    let sample_scale = percent as f32 / e.appearance.active.font_percent as f32;
    let adjust = |label, value| {
        pill(label, M::Appearance(Action::Size(value)), 1)
            .height(34)
            .width(36)
    };
    // CC-56.04 / CC-49.05. Fine-tune by one point. Keep five-point slider steps.
    let size_heading = row![
        text("Font size").size(19),
        horizontal_space(),
        adjust("−", percent.saturating_sub(1)),
        text(format!("{percent}%"))
            .size(16)
            .width(59)
            .align_x(Center)
            .style(|t| text::Style {
                color: Some(tone(t, CYAN))
            }),
        adjust("+", percent.saturating_add(1))
    ]
    .spacing(5)
    .align_y(Center);
    let scale = w::slider(80u16..=200, percent, |pct| M::Appearance(Action::Size(pct)))
        .step(5u16)
        .width(Fill)
        .height(31)
        .style(|t, s| {
            let mut value = w::slider::default(t, s);
            let ink = tone(t, CYAN);
            value.rail.backgrounds = (
                ink.into(),
                if mono(t) {
                    EDGE
                } else {
                    iced::color!(0x2b4c64)
                }
                .into(),
            );
            value.rail.width = 5.;
            value.handle.shape = w::slider::HandleShape::Circle { radius: 9. };
            value.handle.background = Color::WHITE.into();
            value.handle.border_width = 2.;
            value.handle.border_color = ink;
            value
        });
    let preview = container(
        column![
            text("Aa").size(32. * sample_scale),
            text("Timeline").size(15. * sample_scale),
            text("Select a moment to edit.")
                .size(12.5 * sample_scale)
                .style(|t| text::Style {
                    color: Some(tone(t, SUB))
                })
        ]
        .spacing(6)
        .align_x(Center)
        .width(Fill),
    )
    .padding(16)
    .center_x(Fill)
    .style(quiet);
    let text_card = container(
        column![
            size_heading,
            hint("Text and controls scale together across the app."),
            column![scale, row![hint("80%"), horizontal_space(), hint("200%")]].spacing(2),
            preview,
            hint("Apply changes to resize the workspace.")
        ]
        .spacing(16),
    )
    .padding(pad)
    .width(card)
    .style(panel);
    let theme_choice = |name: &'static str, dark: bool| {
        let selected = prefs.ultra_dark == dark;
        let surface = if dark { Color::BLACK } else { PANEL };
        let outline = if dark {
            iced::color!(0x666666)
        } else {
            iced::color!(0x3e789e)
        };
        let sample = container(Space::new(17., 17.)).style(move |_| face(surface, outline, 5., 1.));
        let content = row![sample, text(name).size(13)].spacing(7).align_y(Center);
        button(container(content).center_x(Fill).center_y(Fill))
            .width(Fill)
            .height(43)
            .padding(1)
            .style(move |t, s| style(t, if selected { 2 } else { 1 }, s))
            .on_press(M::Appearance(Action::Dark(dark)))
    };
    let mut contrast = column![
        text("Appearance").size(19),
        hint("Choose the background for the editor and settings."),
        row![
            theme_choice("Navy", false),
            theme_choice("Ultra dark", true)
        ]
        .spacing(8)
    ]
    .spacing(17);
    if prefs.ultra_dark {
        contrast = contrast
            .push(title("Text color"))
            .push(hint("Choose the shade that feels easiest to read."));
        let choice = |ink: Ink| {
            let selected = prefs.ink == ink;
            let chip = container(Space::new(16., 16.))
                .style(move |_| face(ink.color(), ink.color(), 8., 0.));
            let mut label = row![chip, text(ink.hex()).size(12.5), horizontal_space()]
                .spacing(6)
                .align_y(Center);
            if selected {
                label = label.push(glyph("Check").width(15).height(15));
            }
            button(label)
                .padding([11, 10])
                .width(Fill)
                .style(move |t, s| {
                    let mut a = style(t, if selected { 2 } else { 1 }, s);
                    a.border = a.border.rounded(10);
                    a
                })
                .on_press(M::Appearance(Action::Text(ink)))
        };
        if inside >= 286. {
            for pair in Ink::ALL.chunks_exact(2) {
                contrast = contrast.push(row![choice(pair[0]), choice(pair[1])].spacing(9));
            }
        } else {
            for ink in Ink::ALL {
                contrast = contrast.push(choice(ink));
            }
        }
    } else {
        contrast = contrast.push(
            container(
                column![
                    title("Ultra dark"),
                    hint("Use matte black panels and choose from four shades of text.")
                ]
                .spacing(8),
            )
            .width(Fill)
            .padding(16)
            .style(quiet),
        );
    }
    let color_card = container(contrast).padding(pad).width(card).style(panel);
    let mut page = column![
        text("Accessibility").size((width * 0.028).clamp(24., 32.)),
        hint("Adjust the reading size and contrast on this device. Your videos stay unchanged."),
        Space::with_height(3.)
    ]
    .spacing(10)
    .width(width);
    if large {
        page = page.push(row![text_card, color_card].spacing(gap));
    } else {
        page = page.push(text_card).push(color_card);
    }
    page.into()
}
