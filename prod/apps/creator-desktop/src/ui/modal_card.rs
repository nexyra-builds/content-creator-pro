//! CC-58. Decorative modal scaling keeps layout, focus and hit regions stable.
//! The inert variant preserves the workspace tree while a modal owns input.

use crate::Message;
use iced::advanced::{
    Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer,
    widget::{Operation, Tree, tree},
};
use iced::{
    Border, Color, Element, Event, Length, Rectangle, Renderer, Size, Theme, Transformation,
    Vector, event, mouse, window,
};
use std::time::{Duration, Instant};

/// CC-54 / CC-55 / CC-58. Indeterminate report progress has no fabricated
/// percentage. Local redraw requests avoid rebuilding the application tree.
pub(super) fn loading_bar(reduced: bool) -> Element<'static, Message> {
    Element::new(LoadingBar { reduced, height: 6., color: None })
}

/// CC-32 / CC-54. The requested bottom save indicator is white and exactly
/// three logical pixels high; it runs only while a real Auto Save owns work.
pub(super) fn auto_save_bar(reduced: bool) -> Element<'static, Message> {
    Element::new(LoadingBar { reduced, height: 3., color: Some(Color::WHITE) })
}

struct LoadingBar {
    reduced: bool,
    height: f32,
    color: Option<Color>,
}

struct LoadingState {
    started: Instant,
    now: Instant,
}

impl Widget<Message, Theme, Renderer> for LoadingBar {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<LoadingState>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        tree::State::new(LoadingState { started: now, now })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(&self, _: &mut Tree, _: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fill, Length::Fixed(self.height), Size::ZERO))
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        _: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _: &Rectangle,
    ) -> event::Status {
        if !self.reduced
            && let Event::Window(window::Event::RedrawRequested(now)) = event
        {
            tree.state.downcast_mut::<LoadingState>().now = now;
            shell.request_redraw(window::RedrawRequest::At(now + Duration::from_millis(16)));
        }
        event::Status::Ignored
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<LoadingState>();
        let position = if self.reduced {
            0.5
        } else {
            let phase = state
                .now
                .saturating_duration_since(state.started)
                .as_secs_f32()
                * std::f32::consts::TAU
                / 1.6;
            0.5 - 0.5 * phase.cos()
        };
        let quad = |bounds| renderer::Quad {
            bounds,
            border: Border::default().rounded(self.height / 2.),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(
            quad(bounds),
            Color {
                a: 0.15,
                ..self.color.unwrap_or(theme.palette().text)
            },
        );
        renderer.fill_quad(
            quad(Rectangle {
                x: bounds.x + bounds.width * 0.7 * position,
                width: bounds.width * 0.3,
                ..bounds
            }),
            self.color.unwrap_or_else(|| super::tone(theme, super::CYAN)),
        );
    }
}

/// CC-58.03–04. Compress only the drawing of the card around its center.
/// Its controls retain their final layout and native input coordinates.
pub(super) fn card<'a>(content: Element<'a, Message>, scale: f32) -> Element<'a, Message> {
    Element::new(ModalSurface {
        content,
        scale: if scale.is_finite() {
            scale.clamp(0.98, 1.0)
        } else {
            1.0
        },
        interactive: true,
        draw_content: true,
    })
}

/// CC-58 / CC-56. Keep the obscured workspace drawn without allowing its
/// focused inputs, operations or overlays to compete with the active modal.
pub(super) fn inert<'a>(content: Element<'a, Message>, draw_content: bool) -> Element<'a, Message> {
    Element::new(ModalSurface {
        content,
        scale: 1.0,
        interactive: false,
        draw_content,
    })
}

struct ModalSurface<'a> {
    content: Element<'a, Message>,
    scale: f32,
    interactive: bool,
    draw_content: bool,
}

impl Widget<Message, Theme, Renderer> for ModalSurface<'_> {
    fn tag(&self) -> tree::Tag {
        self.content.as_widget().tag()
    }

    fn state(&self) -> tree::State {
        self.content.as_widget().state()
    }

    fn children(&self) -> Vec<Tree> {
        self.content.as_widget().children()
    }

    fn diff(&self, tree: &mut Tree) {
        self.content.as_widget().diff(tree);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content.as_widget().layout(tree, renderer, limits)
    }

    fn operate(
        &self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.interactive {
            self.content
                .as_widget()
                .operate(tree, layout, renderer, operation);
        }
    }

    fn on_event(
        &mut self,
        tree: &mut Tree,
        event: Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) -> event::Status {
        if self.interactive {
            self.content.as_widget_mut().on_event(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            )
        } else {
            event::Status::Ignored
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.interactive {
            self.content
                .as_widget()
                .mouse_interaction(tree, layout, cursor, viewport, renderer)
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        // CC-58 / CC-59. Once the cached backdrop is fully opaque, its
        // covered workspace cannot contribute pixels. Keep layout/state but
        // omit those drawing commands instead of repainting them underneath.
        if !self.draw_content { return; }
        if self.scale == 1.0 {
            self.content
                .as_widget()
                .draw(tree, renderer, theme, style, layout, cursor, viewport);
        } else {
            let center = layout.bounds().center();
            let transform = Transformation::translate(center.x, center.y)
                * Transformation::scale(self.scale)
                * Transformation::translate(-center.x, -center.y);
            renderer.with_transformation(transform, |renderer| {
                self.content
                    .as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            });
        }
    }

    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Message, Theme, Renderer>> {
        if self.interactive {
            self.content
                .as_widget_mut()
                .overlay(tree, layout, renderer, translation)
        } else {
            None
        }
    }
}
