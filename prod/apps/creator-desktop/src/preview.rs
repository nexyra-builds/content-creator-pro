//! CC-60 / CC-08 / CC-48 / CC-58. Render the real Iced view offscreen for design handoff.
//! The byte stream is a splash preview, never a user's media export.
use super::*;
use iced::{Color, Pixels, Rectangle, mouse};
use iced_runtime::{UserInterface, user_interface};
use iced_tiny_skia::{Renderer, graphics::Viewport};
use sha2::{Digest, Sha256};
use std::io::{IsTerminal, Write};

/// CC-08. 30 fps through the first frame after the launch cutoff. Optional single-frame time in ms.
pub fn frames() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let upright = args.first().is_some_and(|a| a == "--upright-frame");
    if !upright && std::io::stdout().is_terminal() {
        return Err("Redirect the raw BGRA stream to a file or video encoder.".into());
    }
    let flag = std::env::args_os().nth(1).unwrap_or_default();
    let settings = flag == "--performance-frame";
    let media = flag == "--media-frame";
    let still = if settings || media || upright {
        Some(launch::END.as_millis() as u64)
    } else {
        std::env::args()
            .nth(2)
            .map(|s| s.parse::<u64>())
            .transpose()?
    };
    // CC-60. The physical area is bounded even at 2x. These captures use
    // the actual workspace renderer without a compositor or window chrome.
    let (width, height, scale): (u32, u32, u32) = if upright {
        if !(4..=5).contains(&args.len())
            || PathBuf::from(&args[1])
                .extension()
                .is_none_or(|e| e != "png")
        {
            return Err("Use --upright-frame NEW.png SIZE SCALE [OWNED_VIDEO]".into());
        }
        let (width, height) = match args[2].to_str() {
            Some("800x720") => (800, 720),
            Some("1024x768") => (1024, 768),
            Some("1440x900") => (1440, 900),
            Some("1920x1080") => (1920, 1080),
            _ => return Err("Unsupported upright capture size. See --help.".into()),
        };
        let scale = match args[3].to_str() {
            Some("1") => 1,
            Some("2") => 2,
            _ => return Err("Use scale 1 or 2.".into()),
        };
        (width, height, scale)
    } else {
        (1440, 900, 1)
    };
    let (w, h) = (width * scale, height * scale);
    let mut pixmap = tiny_skia::Pixmap::new(w, h).ok_or("Frame allocation failed.")?;
    let mut mask = tiny_skia::Mask::new(w, h).ok_or("Mask allocation failed.")?;
    let software = Renderer::new(UI_FONT, Pixels(14.));
    #[cfg(feature = "gpu-ui")]
    let mut renderer = iced::Renderer::Secondary(software);
    #[cfg(not(feature = "gpu-ui"))]
    let mut renderer = software;
    let mut cache = user_interface::Cache::new();
    let mut editor = Editor::default();
    // Only upright captures freeze the palette and zoom across machines.
    // This CLI path is synchronous. It does not modify preferences.
    editor.appearance.active = if upright {
        let mut prefs = accessibility::Preferences::default();
        prefs.reduce_motion = true;
        prefs
    } else {
        accessibility::Preferences::load().unwrap_or_default()
    };
    editor.modal.reduced = editor.appearance.active.reduce_motion;
    editor.appearance.draft = editor.appearance.active;
    editor.appearance.ready = true;
    let mut source_hash = None;
    if upright {
        editor.window_size = Size::new(width as f32, height as f32);
        editor.panel = Panel::Tools;
        editor.tools_drawer = width == 800;
        editor.fullscreen_titlebar.clock = "Jan 01 12:00 PM".into();
        if let Some(source) = args.get(4) {
            let mut file = std::fs::File::open(source)?;
            let before = file.metadata()?;
            if !before.is_file() {
                return Err("Choose a regular local video file.".into());
            }
            let mut hash = Sha256::new();
            let length = std::io::copy(&mut file, &mut hash)?;
            let digest: [u8; 32] = hash.finalize().into();
            source_hash = Some(
                digest
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
            );
            editor.perf.analyzing = Some(digest);
            performance::design_frame(&mut editor, Some(PathBuf::from(source)))?;
            let asset = std::sync::Arc::make_mut(&mut editor.session.items)
                .first_mut()
                .ok_or("Missing media selection.")?;
            let after = std::fs::metadata(source)?;
            if length != before.len()
                || length != after.len()
                || before.modified()? != after.modified()?
                || asset.width == 0
                || asset.height == 0
                || creator_probe::is_still(&asset.format)
            {
                return Err("Choose a stable video source for the owned footage view.".into());
            }
            asset.identity = Some((digest, length));
            let cover = editor
                .perf
                .result
                .as_ref()
                .and_then(|v| v.cover.clone())
                .ok_or("The selected file has no decoded video frame.")?;
            editor.viewer.picture = Some(cover);
            editor.info = "Video ready".into();
        }
        editor.viewer.position = 0;
        editor.viewer.playing = false;
        editor.viewer.hovering = false;
    } else if settings || media {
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
        let viewport = Viewport::with_physical_size(
            Size::new(w, h),
            if upright {
                f64::from(scale)
            } else {
                editor.ui_scale()
            },
        );
        let size = viewport.logical_size();
        let mut view = UserInterface::build(
            editor.view(window::Id::unique()),
            size,
            cache,
            &mut renderer,
        );
        let _ = view.draw(
            &mut renderer,
            &editor.theme(),
            &Default::default(),
            mouse::Cursor::Unavailable,
        );
        #[cfg(feature = "gpu-ui")]
        let iced::Renderer::Secondary(raster) = &mut renderer else {
            return Err("Software renderer unavailable.".into());
        };
        #[cfg(not(feature = "gpu-ui"))]
        let raster = &mut renderer;
        raster.draw::<&str>(
            &mut pixmap.as_mut(),
            &mut mask,
            &viewport,
            &[Rectangle::with_size(size)],
            Color::WHITE,
            &[],
        );
        if upright {
            use creator_contracts::domain::{Point, Rect};
            use serde_json::json;
            let png = PathBuf::from(&args[1]);
            let record = png.with_extension("json");
            let name = png
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("Use a UTF-8 PNG filename.")?;
            let grid = creator_ui::cc_049::arrange_workspace(
                &Default::default(),
                Rect {
                    origin: Point { x: 0., y: 0. },
                    width: w as f32,
                    height: h as f32,
                },
                scale as f32,
                None,
            )
            .map_err(|_| "Cannot resolve editor bounds.")?;
            let bounds = |r: &Rect| {
                [
                    r.origin.x.round() as u32,
                    r.origin.y.round() as u32,
                    (r.origin.x + r.width).round() as u32,
                    (r.origin.y + r.height).round() as u32,
                ]
            };
            let viewer = bounds(&grid.viewer);
            let tools = grid.inspector.as_ref().map_or_else(
                || {
                    [
                        viewer[2].saturating_sub(310 * scale).max(viewer[0]),
                        viewer[1],
                        viewer[2],
                        viewer[3],
                    ]
                },
                bounds,
            );
            let bytes = pixmap.encode_png()?;
            let header = bounds(&grid.header);
            let timeline = bounds(&grid.timeline);
            // Separate the frame gradient, left shell edge and top rim from
            // the footage itself, which can change with decoder selection.
            let rim = [viewer[0], viewer[1], viewer[2], viewer[1] + 8 * scale];
            let current = json!({"file":name,"source_sha256":source_hash,"sha256":format!("{:x}",Sha256::digest(&bytes)),
                "regions":{"header":bounds(&grid.header),"rail":bounds(&grid.rail),
                "asset_cards":bounds(grid.assets.as_ref().ok_or("Missing asset panel.")?),
                "viewer_rim":rim,"inspector":tools,"timeline":bounds(&grid.timeline),
                "gradients":[header[0],header[3],header[2],viewer[1]],
                "borders":[0,32*scale,header[0],timeline[3]]}});
            let mut report = json!({"size":[w,h],"scale":scale,"software":true,
                "compact":editor.tools_drawer,"viewer":if args.len()==5 {"owned"}else{"logo"},
                "playhead":editor.viewer.position,"tab":"Tools","hover":false,
                "settled":true,"upright_client":true,"approved":false,"source_sha256":source_hash});
            if name == "baseline.png" {
                report["baseline"] = current;
            } else {
                let baseline = png.with_file_name("baseline.json");
                if baseline.try_exists()? {
                    let meta = baseline.symlink_metadata()?;
                    if !meta.is_file() || meta.len() > 65536 {
                        return Err("Invalid baseline record.".into());
                    }
                    let prior: serde_json::Value =
                        serde_json::from_slice(&std::fs::read(&baseline)?)?;
                    if !report
                        .as_object()
                        .unwrap()
                        .keys()
                        .filter(|k| k.as_str() != "approved")
                        .all(|k| report[k] == prior[k])
                        || prior["baseline"]["file"] != "baseline.png"
                    {
                        return Err("Baseline conditions differ. Use a separate folder for each configuration.".into());
                    }
                    report["baseline"] = prior["baseline"].clone();
                }
                report["capture"] = current;
            }
            // Never overwrite a reference or grant approval on capture.
            let dir = png
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(std::path::Path::new("."));
            let mut image = tempfile::NamedTempFile::new_in(dir)?;
            image.write_all(&bytes)?;
            image.as_file().sync_all()?;
            let mut metadata = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer_pretty(&mut metadata, &report)?;
            metadata.as_file().sync_all()?;
            if record.try_exists()? {
                return Err("Capture record already exists.".into());
            }
            image.persist_noclobber(&png)?;
            metadata.persist_noclobber(&record)?;
        } else {
            output.write_all(pixmap.data())?;
        }
        cache = view.into_cache();
    }
    Ok(())
}
