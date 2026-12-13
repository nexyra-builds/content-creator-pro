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
    pub snapshot: Option<Handle>,
    pub progress: f32,
    pub blur_opacity: f32,
    pub waiting: bool,
    generation: u64,
    capturing: Option<Instant>,
    waiting_since: Option<Instant>,
    started: Option<Instant>,
    blur_started: Option<Instant>,
    in_flight: bool,
}

impl State {
    /// CC-58. One capture owner at a time. Late results from a dismissed
    /// dialog cannot replace a newer dialog's backdrop. No screen data is saved.
    pub fn sync(&mut self, open: bool) -> Task<Message> {
        if self.open != open {
            self.open = open;
            self.generation = self.generation.wrapping_add(1);
            self.blur = None;
            self.blur_prepared = false;
            self.snapshot = None;
            self.blur_started = None;
            self.started = None;
            self.capturing = None;
            self.progress = if self.reduced { 1. } else { 0. };
            self.blur_opacity = 0.;
            self.waiting = open;
            self.waiting_since = open.then(Instant::now);
        }
        if open && self.waiting && self.capturing.is_none() && !self.in_flight {
            let generation = self.generation;
            self.capturing = Some(Instant::now());
            self.in_flight = true;
            return window::get_latest().then(move |id| match id {
                Some(id) => window::screenshot(id)
                    .map(move |shot| Message::ModalCaptured(generation, Some(shot))),
                None => Task::done(Message::ModalCaptured(generation, None)),
            });
        }
        Task::none()
    }

    /// CC-58. Screenshot acquisition belongs to the window renderer. Expensive
    /// pixel work runs on the blocking pool with a fixed 640-pixel upper bound.
    pub fn captured(&mut self, generation: u64, shot: Option<window::Screenshot>) -> Task<Message> {
        if generation != self.generation || !self.open || !self.waiting {
            self.in_flight = false;
            return Task::none();
        }
        self.waiting = false;
        self.waiting_since = None;
        self.capturing = None;
        self.started = (!self.reduced).then(Instant::now);
        let Some(shot) = shot else {
            self.in_flight = false;
            return Task::none();
        };
        // CC-58 / CC-59. Reuse the captured opaque workspace during the short
        // fade instead of repainting all its gradients and media every frame.
        // Slice shared RGBA bytes to omit the title bar without a pixel copy.
        let (width, height) = (shot.size.width, shot.size.height);
        let mut prepare_full = false;
        if width > 0 && height > 0 && width <= 16_384 && height <= 16_384
            && u64::from(width) * u64::from(height) <= 33_554_432
            && shot.bytes.len() == width as usize * height as usize * 4
            && shot.scale_factor.is_finite() && shot.scale_factor > 0.
        {
            let top = (32. * shot.scale_factor).round().clamp(0., f64::from(height - 1)) as u32;
            self.snapshot = Some(Handle::from_rgba(width, height - top,
                shot.bytes.slice(top as usize * width as usize * 4..)));
            // CC-45 / CC-58. Bound the prepared backdrop to 64 MiB. Larger
            // windows retain the existing small image and linear sampling.
            prepare_full = u64::from(width) * u64::from(height - top) * 4
                <= 64 * 1024 * 1024;
        }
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
                    let small = image::imageops::resize(
                        &*source,
                        (f64::from(width) * ratio).round().max(1.) as u32,
                        (f64::from(height - top) * ratio).round().max(1.) as u32,
                        image::imageops::FilterType::Triangle,
                    );
                    let blurred = image::imageops::blur(&small, 3.5);
                    // CC-58 / CC-59. Software bilinear sampling otherwise
                    // repeats across the entire window on every fade frame.
                    // Perform that interpolation once on this blocking worker;
                    // preserve the full-resolution dimensions and smooth blur.
                    let blurred = if prepare_full {
                        image::imageops::resize(
                            &blurred, width, height - top,
                            image::imageops::FilterType::Triangle,
                        )
                    } else { blurred };
                    Some(Handle::from_rgba(
                        blurred.width(),
                        blurred.height(),
                        blurred.into_raw(),
                    ))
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
        self.blur = image;
        if self.blur.is_none() { self.blur_prepared = false; }
        self.blur_started = (!self.reduced && self.blur.is_some()).then(Instant::now);
        self.blur_opacity = if self.reduced { 1. } else { 0. };
        if self.reduced && self.blur.is_some() { self.snapshot = None; }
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
            self.started = (!self.reduced).then_some(now);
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
        if let Some(start) = self.blur_started {
            let t = (now.saturating_duration_since(start).as_secs_f32() / 0.16).min(1.);
            self.blur_opacity = t * t * (3. - 2. * t);
            if t >= 1. {
                self.blur_started = None;
                self.snapshot = None;
            }
        }
    }

    pub fn animating(&self) -> bool {
        self.open
            && (self.waiting_since.is_some()
                || self.started.is_some()
                || self.blur_started.is_some())
    }
}
