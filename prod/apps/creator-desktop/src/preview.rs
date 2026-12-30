//! CC-08 / CC-48 / CC-58. Render the real Iced view offscreen for design handoff.
//! The byte stream is a splash preview, never a user's media export.
use super::*;
use iced::{Color, Pixels, Rectangle, mouse};
use iced_runtime::{UserInterface, user_interface};
use iced_tiny_skia::{Renderer, graphics::Viewport};
use std::io::{IsTerminal, Write};

/// CC-08. 30 fps through the first frame after the launch cutoff. Optional single-frame time in ms.
pub fn frames() -> Result<(), Box<dyn std::error::Error>> {
    if std::io::stdout().is_terminal() {
        return Err("Redirect the raw BGRA stream to a file or video encoder.".into());
    }
    let flag = std::env::args_os().nth(1).unwrap_or_default();
    let settings = flag == "--performance-frame";
    let media = flag == "--media-frame";
    let still = if settings || media {
        Some(launch::END.as_millis() as u64)
    } else {
        std::env::args()
            .nth(2)
            .map(|s| s.parse::<u64>())
            .transpose()?
    };
    let (w, h) = (1440, 900);
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or("Frame allocation failed.")?;
    let mut mask = tiny_skia::Mask::new(w, h).ok_or("Mask allocation failed.")?;
    let mut renderer = Renderer::new(UI_FONT, Pixels(14.));
    let mut cache = user_interface::Cache::new();
    let mut editor = Editor::default();
    // Design exports use the same per-user scale and palette as the window.
    // This CLI path is synchronous. It does not modify preferences.
    editor.appearance.active = accessibility::Preferences::load().unwrap_or_default();
    editor.modal.reduced = editor.appearance.active.reduce_motion;
    editor.appearance.draft = editor.appearance.active;
    editor.appearance.ready = true;
    if settings || media {
        performance::design_frame(
            &mut editor,
            if media {
                Some(
                    std::env::args_os()
                        .nth(2)
                        .ok_or("Missing local source.")?
                        .into(),
                )
            } else {
                None
            },
        )?;
    }
    let mut output = std::io::stdout().lock();
    let frames = (launch::END.as_secs_f64() * 30.).ceil() as u64 + 1;
    for i in 0..if still.is_some() { 1 } else { frames } {
        editor.advance(
            still
                .map(Duration::from_millis)
                .unwrap_or_else(|| Duration::from_secs_f64(i as f64 / 30.)),
        );
        let viewport = Viewport::with_physical_size(Size::new(w, h), editor.ui_scale());
        let size = viewport.logical_size();
        let mut view = UserInterface::build(editor.view(window::Id::unique()), size, cache, &mut renderer);
        let _ = view.draw(
            &mut renderer,
            &editor.theme(),
            &Default::default(),
            mouse::Cursor::Unavailable,
        );
        renderer.draw::<&str>(
            &mut pixmap.as_mut(),
            &mut mask,
            &viewport,
            &[Rectangle::with_size(size)],
            Color::WHITE,
            &[],
        );
        output.write_all(pixmap.data())?;
        cache = view.into_cache();
    }
    Ok(())
}
