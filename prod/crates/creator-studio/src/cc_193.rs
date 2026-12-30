//! CC-193 · Isolate presenters and key backgrounds with editable edges
//! Assignment: planning/tickets/CC-193.md
//! Prerequisites: CC-39, CC-190

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_ipc::capture::Scene;
#[cfg(feature = "opencv-pip")]
use opencv::{
    core::{self, Mat, Point2f, Size, Vec2f, Vec4f, Vector},
    imgproc,
    prelude::*,
    video,
};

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
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(Failure::Cancelled("CC-193"));
    }
    if w == 0
        || h == 0
        || w > 16384
        || h > 16384
        || frame.stride < w as usize * 4
        || frame.stride.checked_mul(h as usize) != Some(frame.pixels.len())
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
        let reset = state.mirrored != options.mirror
            || state.effect == Backdrop::Original
            || state
                .mask
                .as_ref()
                .is_none_or(|mask| mask.dimensions() != (width, height));
        if reset {
            state.mask = None;
            state.detected_at = None;
            state.mirrored = options.mirror;
        }
        // CC-193.06. Allow time for capture between expensive inference
        // calls. Adapt to measured cost, without changing saved camera
        // dimensions or reverting to the unmasked room on a slow host.
        let interval = state.solve_time.saturating_mul(2).clamp(
            std::time::Duration::from_millis(80),
            std::time::Duration::from_millis(150),
        );
        let refresh = reset || state.last.is_none_or(|t| t.elapsed() >= interval);

        // CC-193.03/.06. The screen can sample the same camera frame several
        // times. Advance tracking only on a new camera timestamp. Never feed a
        // warped edge back into the next solve or across a clock discontinuity.
        #[cfg(feature = "opencv-pip")]
        let new_frame = reset || state.presented != Some(frame.pts);
        #[cfg(feature = "opencv-pip")]
        let mut refresh = refresh && new_frame;
        #[cfg(feature = "opencv-pip")]
        let mut gray = Mat::default();
        #[cfg(feature = "opencv-pip")]
        let mut shift = None;
        #[cfg(feature = "opencv-pip")]
        if new_frame {
            let discontinuity = reset
                || state.presented.is_none_or(|prev| {
                    prev.rate != frame.pts.rate
                        || prev.ticks >= frame.pts.ticks
                        || now
                            .duration_since(state.received.unwrap_or(now))
                            .as_millis()
                            > 150
                });
            if discontinuity {
                state.anchor = None;
                state.velocity = None;
                state.detected_at = None;
                state.mask = None;
                refresh = true;
            }
            state.received = Some(now);
            state.presented = Some(frame.pts);

            let result = (|| -> opencv::Result<Option<[f32; 2]>> {
                // Keep the capture worker's other cores available to the
                // recording pipes and encoder. OpenCV has its own pool.
                static THREADS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
                if !*THREADS.get_or_init(|| core::set_num_threads(1).is_ok()) {
                    return Ok(None);
                }
                let bytes = Mat::from_slice(cam.as_raw())?;
                let pixels = bytes.reshape(4, height as i32)?;
                imgproc::cvt_color_def(&pixels, &mut gray, imgproc::COLOR_RGBA2GRAY)?;
                imgproc::resize(
                    &gray,
                    &mut state.current,
                    Size::new(256, 144),
                    0.,
                    0.,
                    imgproc::INTER_AREA,
                )?;
                if refresh || !state.visible {
                    return Ok(None);
                }
                let (Some((anchor, at)), Some(mask)) = (&state.anchor, &state.mask) else {
                    return Ok(None);
                };
                let dt = frame.pts.ticks.saturating_sub(at.ticks) as f32
                    * at.rate.denominator.get() as f32
                    / at.rate.numerator.get() as f32;
                if !(0.001..=0.15).contains(&dt) {
                    return Ok(None);
                }
                let full =
                    Mat::new_rows_cols_with_data(height as i32, width as i32, mask.as_raw())?;
                let mut small = Mat::default();
                imgproc::resize(
                    &full,
                    &mut small,
                    Size::new(256, 144),
                    0.,
                    0.,
                    imgproc::INTER_NEAREST,
                )?;
                let mut inside = Mat::default();
                imgproc::threshold(&small, &mut inside, 220., 255., imgproc::THRESH_BINARY)?;
                let mut features = Vector::<Point2f>::new();
                imgproc::good_features_to_track(
                    anchor,
                    &mut features,
                    72,
                    0.015,
                    6.,
                    &inside,
                    5,
                    false,
                    0.04,
                )?;
                if features.len() < 6 {
                    return Ok(None);
                }

                // Estimate displacement relative to the last segmentation.
                // Reject features that cannot make the round trip, then
                // require majority support for translation of the presenter.
                let mut next = Vector::<Point2f>::new();
                let mut back = Vector::<Point2f>::new();
                let mut forward = Vector::<u8>::new();
                let mut reverse = Vector::<u8>::new();
                let mut error = Vector::<f32>::new();
                video::calc_optical_flow_pyr_lk_def(
                    anchor,
                    &state.current,
                    &features,
                    &mut next,
                    &mut forward,
                    &mut error,
                )?;
                video::calc_optical_flow_pyr_lk_def(
                    &state.current,
                    anchor,
                    &next,
                    &mut back,
                    &mut reverse,
                    &mut core::no_array(),
                )?;
                let mut offsets = Vec::with_capacity(features.len());
                for i in 0..features.len() {
                    if forward.get(i)? == 0 || reverse.get(i)? == 0 || error.get(i)? > 24. {
                        continue;
                    }
                    let p = features.get(i)?;
                    let q = next.get(i)?;
                    let r = back.get(i)?;
                    if (r.x - p.x).hypot(r.y - p.y) <= 1.0
                        && (0.0..256.).contains(&q.x)
                        && (0.0..144.).contains(&q.y)
                    {
                        offsets.push([q.x - p.x, q.y - p.y]);
                    }
                }
                if offsets.len() < 5 {
                    return Ok(None);
                }
                let mid = offsets.len() / 2;
                let measured = [0, 1].map(|axis| {
                    offsets
                        .select_nth_unstable_by(mid, |a, b| a[axis].total_cmp(&b[axis]))
                        .1[axis]
                });
                let [dx, dy] = measured;
                let support = offsets
                    .iter()
                    .filter(|v| (v[0] - dx).hypot(v[1] - dy) < 1.6)
                    .count();
                if support * 2 <= features.len() || dx.hypot(dy) > 9. {
                    return Ok(None);
                }

                // A constant-velocity Kalman estimate damps small jitter.
                // Clamp the correction to half a proxy pixel and never
                // extrapolate through occlusion or a sudden direction change.
                if state.velocity.is_none() {
                    let mut k = video::KalmanFilter::new_def(2, 2)?;
                    k.set_measurement_matrix(Mat::eye(2, 2, core::CV_32F)?.to_mat()?);
                    k.set_state_post(Mat::from_slice_2d(&[[dx / dt], [dy / dt]])?);
                    state.velocity = Some(k);
                }
                let k = state.velocity.as_mut().unwrap();
                k.predict_def()?;
                let filtered = k.correct(&Mat::from_slice_2d(&[[dx / dt], [dy / dt]])?)?;
                let v = filtered.data_typed::<f32>()?;
                Ok(Some([0, 1].map(|i| {
                    if measured[i].abs() < 0.15 {
                        0.
                    } else {
                        measured[i] + (v[i] * dt - measured[i]).clamp(-0.5, 0.5)
                    }
                })))
            })();
            if result.is_err() || gray.empty() {
                state.current = Mat::default();
                state.velocity = None;
                state.anchor = None;
                gray = Mat::default();
            }
            match result {
                Ok(Some(delta)) => shift = Some(delta),
                Ok(None) if refresh || !state.visible => (),
                _ => {
                    state.velocity = None;
                    state.anchor = None;
                    // Limit retries on low-texture or very dark frames.
                    let retry = state.solve_time.clamp(
                        std::time::Duration::from_millis(32), interval,
                    );
                    refresh = state.last.is_none_or(|t| t.elapsed() >= retry);
                }
            }
        }
        #[cfg(not(feature = "opencv-pip"))]
        let new_frame = refresh;
        if ctx.cancelled.load(Ordering::Relaxed) {
            return Err(Failure::Cancelled("CC-193"));
        }
        if refresh {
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
            if values.len() != N || !values.iter().all(|x| x.is_finite()) {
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
                    && state.detected_at.is_some_and(|t| {
                        t.elapsed().as_millis()
                            < if cfg!(feature = "opencv-pip") {
                                100
                            } else {
                                350
                            }
                    }));
            if detected || !state.visible {
                let mask = image::GrayImage::from_fn(256, 144, |x, y| {
                    if !detected {
                        return image::Luma([0]);
                    }
                    let a = ((values[(y * 256 + x) as usize] - 0.18) / 0.64).clamp(0., 1.);
                    image::Luma([(a * a * (3. - 2. * a) * 255.) as u8])
                });
                state.mask = Some(imageops::resize(&mask, width, height, Triangle));
            }
            #[cfg(feature = "opencv-pip")]
            {
                state.anchor = (detected && !state.current.empty())
                    .then(|| (std::mem::take(&mut state.current), frame.pts));
                if !detected {
                    state.velocity = None;
                }
            }
            let cost = now.elapsed();
            state.solve_time = if reset || state.solve_time.is_zero() {
                cost
            } else {
                (state.solve_time * 3 + cost) / 4
            };
            state.last = Some(now);
        }
        if new_frame {
            #[cfg(feature = "opencv-pip")]
            let matte = {
                let base = state.mask.as_ref().ok_or(invalid.clone())?;
                // CC-193.03. Fit alpha to the current luma edge with a local
                // linear guided filter. Reuse the largest buffers per camera.
                let mut matte = state.refined.take().unwrap_or_else(|| base.clone());
                if matte.dimensions() != base.dimensions() {
                    matte = base.clone();
                }
                let result = (|| -> opencv::Result<()> {
                    if !state.visible || gray.empty() {
                        return Ok(());
                    }
                    let rows = height as i32;
                    let cols = width as i32;
                    let mut warped = Mat::default();
                    if let Some([dx, dy]) = shift {
                        let source = Mat::new_rows_cols_with_data(rows, cols, base.as_raw())?;
                        let transform = Mat::from_slice_2d(&[
                            [1f32, 0., dx * width as f32 / 256.],
                            [0., 1., dy * height as f32 / 144.],
                        ])?;
                        imgproc::warp_affine_def(
                            &source,
                            &mut warped,
                            &transform,
                            Size::new(cols, rows),
                        )?;
                    }
                    let alpha = if warped.empty() {
                        base.as_raw().as_slice()
                    } else {
                        warped.data_bytes()?
                    };
                    // When the model alone consumes half the refresh
                    // interval, retain motion alignment and skip guided
                    // filtering until the measured load recovers.
                    if state.solve_time > interval / 2 {
                        matte.as_mut().copy_from_slice(alpha);
                        return Ok(());
                    }
                    let luma = gray.data_bytes()?;
                    let kernel = Size::new(9, 9);
                    state.moments.clear();
                    state.moments.extend(luma.iter().zip(alpha).map(|(&g, &m)| {
                        let y = f32::from(g) / 255.;
                        let a = f32::from(m) / 255.;
                        Vec4f::from([y, a, y * y, y * a])
                    }));
                    let moments = Mat::new_rows_cols_with_data(rows, cols, &state.moments)?;
                    imgproc::box_filter_def(&moments, &mut state.means, -1, kernel)?;
                    state.coeffs.clear();
                    state
                        .coeffs
                        .extend(state.means.data_typed::<Vec4f>()?.iter().map(|m| {
                            let slope =
                                (m[3] - m[0] * m[1]) / ((m[2] - m[0] * m[0]).max(0.) + 0.0025);
                            Vec2f::from([slope, m[1] - slope * m[0]])
                        }));
                    let fields = Mat::new_rows_cols_with_data(rows, cols, &state.coeffs)?;
                    imgproc::box_filter_def(&fields, &mut state.filtered, -1, kernel)?;
                    let smooth = state.filtered.data_typed::<Vec2f>()?;
                    for (((out, &a), &g), c) in
                        matte.as_mut().iter_mut().zip(alpha).zip(luma).zip(smooth)
                    {
                        *out = if a == 0 || a == 255 {
                            a
                        } else {
                            let fit = c[0] * f32::from(g) + 255. * c[1];
                            ((0.75 * fit + 0.25 * f32::from(a) - 10.) * (255. / 235.)) as u8
                        };
                    }
                    Ok(())
                })();
                if result.is_err() || gray.empty() || !state.visible {
                    matte.as_mut().copy_from_slice(base.as_raw());
                }
                state.refined.insert(matte)
            };
            #[cfg(not(feature = "opencv-pip"))]
            let matte = state.mask.as_mut().ok_or(invalid.clone())?;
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
    let mask = state.mask.as_ref();
    #[cfg(feature = "opencv-pip")]
    let mask = state.refined.as_ref().or(mask);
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
            let mask = mask.ok_or(invalid.clone())?;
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
    solve_time: std::time::Duration,
    effect: creator_ipc::capture::Backdrop,
    back: Option<image::RgbaImage>,
    #[cfg(feature = "opencv-pip")]
    current: Mat,
    #[cfg(feature = "opencv-pip")]
    anchor: Option<(Mat, Timestamp)>,
    #[cfg(feature = "opencv-pip")]
    presented: Option<Timestamp>,
    #[cfg(feature = "opencv-pip")]
    received: Option<std::time::Instant>,
    #[cfg(feature = "opencv-pip")]
    velocity: Option<video::KalmanFilter>,
    #[cfg(feature = "opencv-pip")]
    refined: Option<image::GrayImage>,
    #[cfg(feature = "opencv-pip")]
    moments: Vec<Vec4f>,
    #[cfg(feature = "opencv-pip")]
    means: Mat,
    #[cfg(feature = "opencv-pip")]
    coeffs: Vec<Vec2f>,
    #[cfg(feature = "opencv-pip")]
    filtered: Mat,
}
