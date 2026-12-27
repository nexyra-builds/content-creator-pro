//! CC-193 · Isolate presenters and key backgrounds with editable edges
//! Assignment: planning/tickets/CC-193.md
//! Prerequisites: CC-39, CC-190

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_ipc::capture::Scene;

/// CC-193. Scenes are composited into the portable recording.
pub static SCENES: [(Scene, &[u8]); 10] = [
    (Scene::Atrium, include_bytes!("../assets/scenes/atrium.jpg")),
    (
        Scene::Crystal,
        include_bytes!("../assets/scenes/crystal.jpg"),
    ),
    (
        Scene::Earthrise,
        include_bytes!("../assets/scenes/earthrise.jpg"),
    ),
    (Scene::Lounge, include_bytes!("../assets/scenes/lounge.jpg")),
    (
        Scene::Library,
        include_bytes!("../assets/scenes/library.jpg"),
    ),
    (Scene::Garden, include_bytes!("../assets/scenes/garden.jpg")),
    (
        Scene::Executive,
        include_bytes!("../assets/scenes/executive.jpg"),
    ),
    (Scene::Loft, include_bytes!("../assets/scenes/loft.jpg")),
    (Scene::Study, include_bytes!("../assets/scenes/study.jpg")),
    (
        Scene::Skyline,
        include_bytes!("../assets/scenes/skyline.jpg"),
    ),
];

/// CC-193 · Isolate presenters and key backgrounds with editable edges
///
/// Build foreground extraction and replacement with color keys, luminance keys and local subject segmentation.
///
/// Users can place graphics behind a person or replace a webcam background without losing the editable foreground.
///
/// # Implementation checklist
/// - [ ] `CC-193.01` Accept chroma and luma samples with tolerance controls.
/// - [ ] `CC-193.02` Provide local person and object selection.
/// - [ ] `CC-193.03` Expose edge refinement, matte preview, opacity and blend controls.
/// - [ ] `CC-193.04` Composite blur, custom background or intervening graphics using declared alpha.
/// - [ ] `CC-193.05` Persist matte corrections with source time.
/// - [ ] `CC-193.06` Provide a simpler fallback when realtime processing cannot keep up.
///
/// # Required behavior and failure handling
/// Test hair, motion and low contrast over contrasting backgrounds. Disable segmentation or remove an optional model and verify the user retains source video and manual key or shape controls.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-193.02/.04/.06. Process only a bounded camera proxy. Cache the
/// presenter mask across video frames and keep the full original unchanged.
pub fn key_presenter_matte(
    ctx: &TaskContext,
    frame: &VideoFrame,
    options: creator_ipc::capture::Tuning,
    state: &mut Presenter,
    grid: bool,
) -> Result<VideoFrame, Failure> {
    use creator_ipc::capture::Backdrop;
    use image::{
        RgbaImage,
        imageops::{self, FilterType::Triangle},
    };
    use std::sync::atomic::Ordering;
    let [w, h] = frame.size;
    let invalid = Failure::Invalid("CC-193");
    if w == 0
        || h == 0
        || w > 16384
        || h > 16384
        || frame.stride != w as usize * 4
        || frame.pixels.len() != frame.stride * h as usize
        || frame.format != "bgra8"
    {
        return Err(invalid);
    }
    let scale = (640. / w as f32).min(480. / h as f32).min(1.);
    let width = ((w as f32 * scale).round() as u32).max(1);
    let height = ((h as f32 * scale).round() as u32).max(1);
    let mut cam = RgbaImage::from_fn(width, height, |x, y| {
        let col = if options.mirror { width - 1 - x } else { x };
        let i = (y * h / height) as usize * frame.stride + (col * w / width) as usize * 4;
        image::Rgba([
            frame.pixels[i + 2],
            frame.pixels[i + 1],
            frame.pixels[i],
            255,
        ])
    });
    let effect = options.backdrop;
    if effect != Backdrop::Original {
        let now = std::time::Instant::now();
        if state.mirrored != options.mirror || state.effect == Backdrop::Original {
            state.mask = None;
            state.mirrored = options.mirror;
        }
        if state
            .mask
            .as_ref()
            .is_none_or(|mask| mask.dimensions() != (width, height))
            || state.last.is_none_or(|t| t.elapsed().as_millis() >= 80)
        {
            const N: usize = 256 * 144;
            // Adjust exposure only on the model input. Ignore tiny highlights
            // and black borders so a dim face still has usable contrast.
            let proxy = imageops::resize(&cam, 256, 144, Triangle);
            let mut histogram = [0usize; 256];
            let luma = |p: &image::Rgba<u8>| {
                (54 * p[0] as usize + 183 * p[1] as usize + 19 * p[2] as usize) >> 8
            };
            for p in proxy.pixels() {
                histogram[luma(p)] += 1;
            }
            let percentile = |count: usize| {
                let mut sum = 0;
                histogram
                    .iter()
                    .position(|n| {
                        sum += n;
                        sum >= count
                    })
                    .unwrap_or(255) as f32
            };
            let white = percentile(N * 95 / 100);
            let dark = (1. - white / 128.).clamp(0., 1.);
            let black = percentile(N / 100) * dark;
            let gain = (160. / (white - black).max(5.)).clamp(1., 32.);
            let mut rgb = vec![0f32; N * 3];
            for (i, p) in proxy.pixels().enumerate() {
                // Prefer luminance over noisy chroma at very low light levels.
                let grey = luma(p) as f32;
                for c in 0..3 {
                    let value = f32::from(p[c]) * (1. - dark) + grey * dark;
                    rgb[i + c * N] = ((value - black) * gain / 255.).clamp(0., 1.);
                }
            }
            let error = Failure::Unavailable("CC-193");
            if state.net.is_none() {
                state.net = Some(
                    rten::Model::load_static_slice(include_bytes!(
                        "../assets/selfie-landscape.onnx"
                    ))
                    .map_err(|e| {
                        eprintln!("Presenter model: {e}");
                        error.clone()
                    })?,
                );
            }
            let input = rten_tensor::NdTensor::from_data([1, 3, 144, 256], rgb);
            let result: rten_tensor::Tensor<f32> = state
                .net
                .as_ref()
                .unwrap()
                .run_one(input.into(), None)
                .map_err(|e| {
                    eprintln!("Presenter mask: {e}");
                    error.clone()
                })?
                .try_into()
                .map_err(|_| error)?;
            let values = result.into_data();
            if values.len() != N {
                return Err(invalid);
            }
            // Hold a good matte briefly through a missed detection. Never show
            // the unmasked room automatically when the model loses its subject.
            let detected = values.iter().filter(|&&a| a > 0.5).take(N / 100).count() >= N / 100;
            if detected {
                state.detected_at = Some(now);
            }
            state.visible = detected
                || (state.mask.is_some()
                    && state
                        .detected_at
                        .is_some_and(|t| t.elapsed().as_millis() < 350));
            if detected || !state.visible {
                let mask = image::GrayImage::from_fn(256, 144, |x, y| {
                    let a = ((values[(y * 256 + x) as usize] - 0.18) / 0.64).clamp(0., 1.);
                    image::Luma([(a * a * (3. - 2. * a) * 255.) as u8])
                });
                let mut matte = imageops::resize(&mask, width, height, Triangle);
                // CC-193.03. A bright wall or chair can get grouped with the
                // head. Follow narrow, neutral highlights from known room
                // pixels to the first color edge. Never key isolated whites
                // (eyes, teeth, lettering) or cut through a broad light shirt.
                let pitch = width as usize;
                let reach = (pitch / 10).max(1);
                for (row, pixels) in matte.as_mut().chunks_exact_mut(pitch).zip(cam.rows()) {
                    let mut start = 0;
                    let mut outside = 0;
                    let mut peak = 0;
                    let whites = pixels.map(|p| {
                        let [r, g, b, _] = p.0;
                        let lo = r.min(g).min(b);
                        let hi = r.max(g).max(b);
                        if hi - lo <= 38 { lo } else { 0 }
                    });
                    // Flush the last run at the right edge as well.
                    for (x, light) in whites.chain([0]).enumerate() {
                        if light >= 158 {
                            if row[x] < 32 {
                                outside += 1;
                                peak = peak.max(light);
                            }
                            continue;
                        }
                        let inside = x - start - outside;
                        if outside >= 2 && peak >= 185 && inside > 0 && inside <= reach {
                            row[start..x].fill(0);
                        }
                        start = x + 1;
                        outside = 0;
                        peak = 0;
                    }
                }
                state.mask = Some(matte);
            }
            state.last = Some(now);
        }
        if effect == Backdrop::Blur {
            let small = imageops::resize(&cam, 32, 20, Triangle);
            state.back = Some(imageops::resize(
                &imageops::blur(&small, 1.8),
                width,
                height,
                Triangle,
            ));
        } else if state.effect != effect
            || state
                .back
                .as_ref()
                .is_none_or(|b| b.dimensions() != (width, height))
        {
            state.back = Some(if matches!(effect, Backdrop::Image | Backdrop::Scene(_)) {
                // Crop BEFORE resampling. A portrait image or a wide logo
                // never allocates an enormous intermediate just to fill PiP.
                let decoded;
                let source = if let Backdrop::Scene(scene) = effect {
                    let (_, bytes) = SCENES
                        .iter()
                        .find(|(s, _)| *s == scene)
                        .ok_or(invalid.clone())?;
                    decoded = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
                        .map_err(|_| Failure::Unavailable("CC-193"))?;
                    &decoded
                } else {
                    state.brand.as_ref().ok_or(invalid.clone())?
                };
                let (sw, sh) = (source.width(), source.height());
                let crop_w = sw.min((sh * width + height / 2) / height).max(1);
                let crop_h = sh.min((sw * height + width / 2) / width).max(1);
                source
                    .crop_imm((sw - crop_w) / 2, (sh - crop_h) / 2, crop_w, crop_h)
                    .resize_exact(width, height, imageops::FilterType::Lanczos3)
                    .into_rgba8()
            } else {
                let (base, a, b) = match effect {
                    Backdrop::Aurora => ([8., 17., 46.], [0., 128., 138.], [91., 33., 139.]),
                    Backdrop::Dusk => ([47., 22., 61.], [149., 48., 65.], [174., 110., 24.]),
                    _ => ([10., 14., 22.], [54., 68., 82.], [19., 36., 54.]),
                };
                RgbaImage::from_fn(width, height, |x, y| {
                    let u = x as f32 / width as f32;
                    let v = y as f32 / height as f32;
                    let l = (-3. * ((u - 0.1).powi(2) + (v - 0.18).powi(2))).exp();
                    let r = (-4. * ((u - 0.92).powi(2) + (v - 0.75).powi(2))).exp();
                    let color = |i: usize| (base[i] + a[i] * l + b[i] * r) as u8;
                    image::Rgba([color(0), color(1), color(2), 255])
                })
            });
        }
    }
    state.effect = effect;
    let contrast = 1. + f32::from(options.contrast) * 0.01;
    for (x, y, p) in cam.enumerate_pixels_mut() {
        if x == 0 && ctx.cancelled.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled("CC-193"));
        }
        for c in 0..3 {
            let value =
                (f32::from(p[c]) - 128.) * contrast + 128. + f32::from(options.brightness) * 2.;
            p[c] = value as u8;
        }
        if effect != Backdrop::Original {
            let mask = state.mask.as_ref().ok_or(invalid.clone())?;
            if mask.dimensions() != (width, height) {
                return Err(invalid);
            }
            let alpha = u32::from(mask[(x, y)][0]);
            let back = state.back.as_ref().unwrap()[(x, y)];
            for c in 0..3 {
                p[c] = ((u32::from(p[c]) * alpha + u32::from(back[c]) * (255 - alpha) + 127) / 255)
                    as u8;
            }
        }
        if grid
            && options.grid
            && (x == width / 3 || x == 2 * width / 3 || y == height / 3 || y == 2 * height / 3)
        {
            for c in 0..3 {
                p[c] = p[c] / 2 + 126;
            }
        }
        p.0.swap(0, 2);
    }
    Ok(VideoFrame {
        size: [width, height],
        stride: width as usize * 4,
        pixels: cam.into_raw(),
        pts: frame.pts,
        format: frame.format.clone(),
        color_space: frame.color_space.clone(),
    })
}

#[derive(Default)]
pub struct Presenter {
    pub brand: Option<image::DynamicImage>,
    pub visible: bool,
    mirrored: bool,
    detected_at: Option<std::time::Instant>,
    mask: Option<image::GrayImage>,
    net: Option<rten::Model>,
    last: Option<std::time::Instant>,
    effect: creator_ipc::capture::Backdrop,
    back: Option<image::RgbaImage>,
}
