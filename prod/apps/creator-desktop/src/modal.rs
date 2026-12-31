//! CC-54 / CC-58. Shared modal decoration, independent of project/edit state.
//! The user's modal-blur direction supersedes CC-58.05's original no-blur
//! preference. Capture once; resize and blur off-thread; never filter per frame.
use super::{Duration, Instant, Message};
use creator_contracts::domain::{MotionCurve, MotionSample, Point};
use iced::{Task, widget::image::Handle, window};

#[derive(Default)]
pub(super) struct State {
    pub open: bool,
    pub reduced: bool,
    pub blur: Option<Handle>,
    /// CC-58 / CC-59. Exact captured physical dimensions, prepared off-thread.
    /// The renderer can sample these pixels without repeating interpolation.
    pub blur_prepared: bool,
    pub progress: f32,
    pub drawer: f32,
    // CC-58 / CC-147. Only the tab highlight moves, never its hit targets.
    pub studio_highlight: f32,
    pub studio_motion: Option<(Instant, MotionCurve)>,
    pub dismissal: f32,
    pub decoration: Option<(Instant, MotionCurve)>,
    pub waiting: bool,
    generation: u64,
    capturing: Option<Instant>,
    waiting_since: Option<Instant>,
    started: Option<Instant>,
    in_flight: bool,
}

impl State {
    /// CC-58. One capture owner at a time. Late results from a dismissed
    /// dialog cannot replace a newer dialog's backdrop. No screen data is saved.
    pub fn sync(&mut self, open: bool, immediate: bool) -> Task<Message> {
        let mut fallback = Task::none();
        if self.open != open || (immediate && self.waiting) {
            self.open = open;
            self.generation = self.generation.wrapping_add(1);
            self.blur = None;
            self.blur_prepared = false;
            self.started = None;
            self.capturing = None;
            // Deletion must be interactive on the first frame. Avoid a window
            // readback, the blur worker and its timeout for these short prompts.
            self.progress = if self.reduced || immediate { 1. } else { 0. };
            self.waiting = open && !immediate;
            self.waiting_since = self.waiting.then(Instant::now);
            if self.waiting {
                fallback = Task::perform(
                    async {
                        tokio::time::sleep(Duration::from_millis(500)).await;
                        Instant::now()
                    },
                    Message::ModalTick,
                );
            }
        }
        if open && self.waiting && self.capturing.is_none() && !self.in_flight {
            let generation = self.generation;
            self.capturing = Some(Instant::now());
            self.in_flight = true;
            let capture = window::get_oldest().then(move |id| match id {
                Some(id) => window::screenshot(id)
                    .map(move |shot| Message::ModalCaptured(generation, Some(shot))),
                None => Task::done(Message::ModalCaptured(generation, None)),
            });
            return Task::batch([fallback, capture]);
        }
        fallback
    }

    /// CC-58. Screenshot acquisition belongs to the window renderer. Expensive
    /// pixel work runs on the blocking pool with a fixed 640-pixel upper bound.
    pub fn captured(&mut self, generation: u64, shot: Option<window::Screenshot>, dark: bool) -> Task<Message> {
        // The timeout releases the dialog, not the current capture. A busy
        // renderer can deliver this message after the timeout on a 4K display.
        if generation != self.generation || !self.open {
            self.in_flight = false;
            return Task::none();
        }
        self.capturing = None;
        let Some(shot) = shot else {
            self.blurred(generation, None);
            return Task::none();
        };
        // CC-45 / CC-58. Bound the prepared backdrop to 64 MiB. Larger
        // windows retain the small image and linear sampling.
        let prepare_full = u64::from(shot.size.width) * u64::from(shot.size.height)
            <= (64 * 1024 * 1024) / 4;
        self.blur_prepared = prepare_full;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let (width, height) = (shot.size.width, shot.size.height);
                    if width == 0
                        || height == 0
                        || width > 16_384
                        || height > 16_384
                        || u64::from(width) * u64::from(height) > 33_554_432
                        || !shot.scale_factor.is_finite()
                        || shot.scale_factor <= 0.
                    {
                        return None;
                    }
                    // Borrow the screenshot's shared byte allocation directly.
                    // Filter the small image before preparing display pixels.
                    let pixels = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
                        width, height, shot.bytes,
                    )?;
                    // Keep the persistent File/Help bar outside the blurred content.
                    let top = (32. * shot.scale_factor)
                        .round()
                        .clamp(0., f64::from(height - 1)) as u32;
                    let source = image::imageops::crop_imm(&pixels, 0, top, width, height - top);
                    let ratio = (640. / f64::from(width.max(height - top))).min(1.);
                    let small = image::imageops::thumbnail(
                        &*source,
                        (f64::from(width) * ratio).round().max(1.) as u32,
                        (f64::from(height - top) * ratio).round().max(1.) as u32,
                    );
                    // Black panels need more of their original contrast to
                    // keep the workspace visible through the blur.
                    let mut blurred = image::imageops::blur(&small, if dark { 2.4 } else { 3.5 });
                    let brightness = if dark { 80 } else { 45 };
                    // Paint dimming into the opaque backdrop once. The modal
                    // then owns the only pixels painted over the workspace.
                    for pixel in blurred.pixels_mut() {
                        for channel in &mut pixel.0[..3] {
                            *channel = ((u16::from(*channel) * brightness + 50) / 100) as u8;
                        }
                        pixel.0[3] = 255;
                    }
                    let (w, h) = blurred.dimensions();
                    if !prepare_full {
                        return Some(Handle::from_rgba(w, h, blurred.into_raw()));
                    }
                    // Separable bilinear expansion. Each source scanline is
                    // expanded once, then reused across consecutive output rows.
                    let span = |i: u32, src: u32, dst: u32| {
                        let p = ((i as f32 + 0.5) * src as f32 / dst as f32 - 0.5)
                            .clamp(0., (src - 1) as f32);
                        (p as u32, (p as u32 + 1).min(src - 1), (p.fract() * 256.) as u16)
                    };
                    let mix = |a: u8, b: u8, f: u16| {
                        ((u16::from(a) * (256 - f) + u16::from(b) * f + 128) >> 8) as u8
                    };
                    let stride = width as usize * 4;
                    let mut rows = [vec![0; stride], vec![0; stride]];
                    let mut next = 0;
                    let mut backdrop = vec![0; stride * (height - top) as usize];
                    for (y, output) in backdrop.chunks_exact_mut(stride).enumerate() {
                        let (a, b, f) = span(y as u32, h, height - top);
                        while next <= b {
                            for (x, pixel) in rows[(next % 2) as usize].chunks_exact_mut(4).enumerate() {
                                let (l, r, weight) = span(x as u32, w, width);
                                let left = blurred.get_pixel(l, next);
                                let right = blurred.get_pixel(r, next);
                                for c in 0..4 { pixel[c] = mix(left[c], right[c], weight); }
                            }
                            next += 1;
                        }
                        for ((out, &l), &r) in output.iter_mut()
                            .zip(&rows[(a % 2) as usize]).zip(&rows[(b % 2) as usize])
                        {
                            *out = mix(l, r, f);
                        }
                    }
                    Some(Handle::from_rgba(width, height - top, backdrop))
                })
                .await
                .ok()
                .flatten()
            },
            move |image| Message::ModalBlurred(generation, image),
        )
    }

    pub fn blurred(&mut self, generation: u64, image: Option<Handle>) {
        self.in_flight = false;
        if generation != self.generation || !self.open {
            return;
        }
        if self.waiting {
            self.waiting = false;
            self.waiting_since = None;
            self.started = (!self.reduced && image.is_some()).then(Instant::now);
            if self.started.is_none() {
                self.progress = 1.;
            }
        }
        self.blur = image;
    }

    /// CC-58. Sample elapsed time rather than frame count. Sleeping or slow
    /// frames settle through the bounded mapped spring, with no idle timer.
    pub fn tick(&mut self, now: Instant) {
        if self
            .waiting_since
            .is_some_and(|start| now.saturating_duration_since(start) >= Duration::from_millis(500))
        {
            // A missing/closing window must not strand the application in a
            // hidden modal. Keep the in-flight owner until its response arrives.
            self.waiting = false;
            self.waiting_since = None;
            self.capturing = None;
            self.progress = 1.;
        }
        if let Some((start, curve)) = &self.studio_motion {
            let elapsed = now.saturating_duration_since(*start);
            let (at, target) = curve.keys.last().unwrap();
            if self.reduced || elapsed.saturating_sub(*at) >= Duration::from_millis(220) {
                self.studio_highlight = target.offset.x;
                self.studio_motion = None;
            } else {
                self.studio_highlight = creator_ui::cc_058::sample_liquid_motion(
                    &Default::default(), curve, elapsed, false,
                ).map_or(target.offset.x, |sample| sample.offset.x.clamp(0., 2.));
            }
        }
        if let Some((start, curve)) = &self.decoration {
            let elapsed = now.saturating_duration_since(*start);
            let goal = curve.keys.last().map_or(0.,|k| k.1.offset.x);
            if self.reduced || elapsed.saturating_sub(curve.keys.last().unwrap().0) >= Duration::from_millis(240) {
                self.drawer = goal;
                self.dismissal = 0.;
                self.decoration = None;
            } else if let Ok(value) = creator_ui::cc_058::sample_liquid_motion(
                &Default::default(),curve,elapsed,false) {
                self.drawer = value.offset.x.clamp(0.,1.);
                self.dismissal = value.offset.y.clamp(0.,1.);
            }
        }
        if let Some(start) = self.started {
            let sample = |opacity| MotionSample {
                offset: Point { x: 0., y: 0. },
                scale: 1.,
                opacity,
            };
            let curve = MotionCurve {
                keys: vec![(Duration::ZERO, sample(0.)), (Duration::ZERO, sample(1.))],
            };
            self.progress = creator_ui::cc_058::sample_liquid_motion(
                &Default::default(),
                &curve,
                now.saturating_duration_since(start),
                self.reduced,
            )
            .map(|value| value.opacity)
            .unwrap_or(1.);
            if self.progress == 1. {
                self.started = None;
            }
        }
    }

    pub fn animating(&self) -> bool {
        self.studio_motion.is_some() || self.decoration.is_some() || self.open && self.started.is_some()
    }
}
