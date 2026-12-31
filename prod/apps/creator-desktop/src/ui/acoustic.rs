//! CC-118 / NEA-05. Points come from separated stereo samples before gain.
//! Voice colors follow local embedding matches. Pitch is only a display coordinate.
use super::*;
use std::cell::RefCell;
use std::sync::atomic::Ordering;
pub(super) const NAMES: [&str; 11] = [
    "Speech",
    "Background",
    "Rumble",
    "Air / hiss",
    "Speaker A",
    "Speaker B",
    "Speaker C",
    "Speaker D",
    "Transients",
    "Impacts",
    "Residual noise",
];
pub(super) const COLORS: [Color; 11] = [
    iced::color!(0xb4c3f8),
    iced::color!(0x68d9ef),
    iced::color!(0xffcb70),
    iced::color!(0xc398ff),
    iced::color!(0x70f5be),
    iced::color!(0xff8499),
    iced::color!(0xffa571),
    iced::color!(0xd2ee7b),
    iced::color!(0xff8b32),
    iced::color!(0x619bff),
    iced::color!(0xfda0ff),
];
pub(super) enum Plot<'a> {
    Chart(&'a crate::AcousticPanel),
    Grip(Size),
}

struct ChartDrag {
    owner: std::sync::Weak<crate::AcousticMonitor>,
    press: Point,
    origin: f32,
    zoom: f32,
    lane: Option<usize>,
    playhead: Option<i64>,
    previous: Option<(usize, i64, i64)>,
    moved: bool,
}

#[derive(Default)]
pub(super) struct Hover {
    multi: bool,
    shift: bool,
    drag: Option<ChartDrag>,
    samples: RefCell<Vec<(Point, usize, crate::Ridge)>>,
    choice: u16,
    menu: Option<usize>,
    buttons: std::cell::Cell<Option<(usize, [Rectangle; 3])>>,
    head: std::cell::Cell<Option<(f32, i64)>>,
    labels: RefCell<Vec<(Rectangle, usize)>>,
}
impl canvas::Program<M> for Plot<'_> {
    type State = Hover;
    fn mouse_interaction(&self, s: &Hover, b: Rectangle, c: mouse::Cursor) -> mouse::Interaction {
        if let Some(drag) = &s.drag {
            return if drag.lane.is_some() { mouse::Interaction::Crosshair } else { mouse::Interaction::Grabbing };
        }
        if let Some(p) = c.position_in(b) {
            if matches!(self, Self::Grip(_)) {
                return mouse::Interaction::ResizingDiagonallyUp;
            }
            if s.buttons.get().is_some_and(|(_,buttons)|buttons.iter().any(|r|r.contains(p))) {
                return mouse::Interaction::Pointer;
            }
            if !s.shift && (6. ..=b.height-55.).contains(&p.y)
                && s.head.get().is_some_and(|(x,_)|(p.x-x).abs()<=7.) {
                return mouse::Interaction::Grab;
            }
            if s.shift && p.x >= 12. && p.x <= b.width - 134. && p.y >= 12. && p.y <= b.height - 55. {
                return mouse::Interaction::Crosshair;
            }
            if s.labels.borrow().iter().any(|(rect, _)| rect.contains(p))
                || s.samples.borrow().iter().any(|(q, ..)| p.distance(*q) < 8.)
            {
                return mouse::Interaction::Pointer;
            }
            if matches!(self, Self::Chart(a) if a.zoom > 1.) && p.x >= 12. && p.x <= b.width - 134.
                && p.y >= 12. && p.y <= b.height - 55. {
                return mouse::Interaction::Grab;
            }
            return mouse::Interaction::Crosshair;
        }
        mouse::Interaction::default()
    }
    fn update(
        &self,
        s: &mut Hover,
        e: canvas::Event,
        b: Rectangle,
        c: mouse::Cursor,
    ) -> (canvas::event::Status, Option<M>) {
        use canvas::event::Status::{Captured, Ignored};
        if let Self::Grip(size) = self {
            if matches!(
                e,
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            ) && let Some(point) = c.position().filter(|p| b.contains(*p))
            {
                return (Captured, Some(M::TrackerGrip(point, *size)));
            }
            return (Ignored, None);
        }
        if s.menu.is_some() && matches!(e, canvas::Event::Mouse(mouse::Event::CursorLeft)) {
            s.menu = None;
            return (Ignored, Some(M::Pulse));
        }
        if let canvas::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(k)) = e {
            s.multi = k.control() || k.command();
            s.shift = k.shift();
        }
        let Self::Chart(a) = self else { return (Ignored, None) };
        let w = (b.width - 146.).max(5.);
        let mut click = None;
        if let Some(drag) = &mut s.drag {
            if drag.owner.as_ptr() != std::sync::Arc::as_ptr(&a.monitor) {
                s.drag = None;
            } else if matches!(e, canvas::Event::Mouse(mouse::Event::CursorLeft)
                | canvas::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape), .. }))
            {
                let restore = if let Some(t)=drag.playhead {M::ListenSeek(t,true)} else if drag.lane.is_some() { M::ListenMark(drag.previous) } else { M::ListenPan(drag.origin) };
                s.drag = None;
                return (Captured, Some(restore));
            } else if matches!(e, canvas::Event::Mouse(mouse::Event::WheelScrolled { .. })) {
                return (Captured, None);
            } else if matches!(e, canvas::Event::Mouse(mouse::Event::CursorMoved { .. }
                | mouse::Event::ButtonReleased(mouse::Button::Left))) {
                let release = matches!(e, canvas::Event::Mouse(mouse::Event::ButtonReleased(_)));
                let x = c.position().map_or(drag.press.x, |p| p.x - b.x);
                let dx = x - drag.press.x;
                drag.moved |= dx.abs() >= 3.;
                if drag.moved || drag.playhead.is_some() {
                    let action = if drag.lane.is_some() || drag.playhead.is_some() {
                        let full = (a.end - a.start).max(1);
                        let span = ((full as f64 / f64::from(drag.zoom)).round() as i64).clamp(1, full);
                        let begin = a.start + ((f64::from(drag.origin) * full as f64).round() as i64).clamp(0, full - span);
                        let tick = |px: f32| begin + (f64::from(((px - 12.) / w).clamp(0., 1.)) * span as f64).round() as i64;
                        let (l, r) = (tick(drag.press.x), tick(x));
                        if let Some(original)=drag.playhead {
                            let limit=a.spike.as_ref().filter(|_|a.proxy.is_none())
                                .and_then(|v|v.blocks.last().map(|last|last.1-v.at)).unwrap_or(full);
                            M::ListenSeek((original+r-l).clamp(0,(limit-1).max(0)),release)
                        } else {
                            M::ListenMark((l != r).then_some((drag.lane.unwrap(), l.min(r), l.max(r))))
                        }
                    } else {
                        M::ListenPan(drag.origin - dx / (w * drag.zoom))
                    };
                    if release { s.drag = None; }
                    return (Captured, Some(action));
                }
                if !release { return (Captured, None); }
                let drag = s.drag.take().unwrap();
                if drag.lane.is_some() { return (Captured, None); }
                // A click on a zoomed waveform still auditions the original hit.
                click = Some(drag.press);
            }
        }
        if let Some(p) = click.or_else(|| c.position_in(b)) {
            if let canvas::Event::Mouse(mouse::Event::WheelScrolled { delta }) = e {
                let left = 12.;
                let focus = Point::new(
                    (p.x - left) / (b.width - left - 134.).max(5.),
                    (p.y - 12.) / (b.height - 67.).max(1.),
                );
                if (0.0..=1.).contains(&focus.x) && (0.0..=1.).contains(&focus.y) {
                    let amount = match delta {
                        mouse::ScrollDelta::Pixels { x, y } => (if y.abs() >= x.abs() {y} else {x}) * 0.003,
                        mouse::ScrollDelta::Lines { x, y } => (if y.abs() >= x.abs() {y} else {x}) * 0.06,
                    };
                    return (
                        Captured,
                        (amount.is_finite() && amount != 0.)
                            .then_some(M::ListenZoom(amount, focus)),
                    );
                }
            }
            if click.is_some() || matches!(
                e,
                canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            ) {
                if let Some((slot,buttons))=s.buttons.get()
                    && s.menu==Some(slot) && a.spike.is_none()
                    && let Some(index)=buttons.iter().position(|rect|rect.contains(p)) {
                    if index==2 {
                        s.menu=None;
                        return (Captured,Some(M::SignalMenu(slot)));
                    }
                    return (Captured,Some(M::ListenSource(slot,index==1)));
                }
                let head = s.head.get().filter(|(x,_)| !s.shift && (p.x-x).abs()<=7.
                    && (6. ..=b.height-55.).contains(&p.y)).map(|v|v.1);
                if click.is_none() && (head.is_some() || (12. ..=12. + w).contains(&p.x)
                    && (12. ..=b.height - 55.).contains(&p.y) && (s.shift || a.zoom > 1.))
                {
                    let lane = if s.shift {
                        let Some(slot) = s.labels.borrow().iter().find(|(rect, _)| p.y >= rect.y && p.y < rect.y + rect.height).map(|v|v.1)
                            else { return (Captured, None) };
                        if a.spike.is_some() || a.monitor.finish_mix.load(Ordering::Acquire)
                            || a.proxy.is_some_and(|(_,mask)|mask & (1<<slot)!=0) {
                            return (Captured, None);
                        }
                        Some(slot)
                    } else { None };
                    s.menu = None;
                    s.choice = 0;
                    s.drag = Some(ChartDrag {
                        owner: std::sync::Arc::downgrade(&a.monitor), press:p, origin:a.zoom_origin.x,
                        zoom:a.zoom, lane, playhead:head, previous:a.marked, moved:false,
                    });
                    return (Captured, Some(head.map_or(M::ListenPan(a.zoom_origin.x),|t|M::ListenSeek(t,false))));
                }
                let mut hits = 0u16;
                if let Some((rect, i)) = s.labels.borrow().iter().find(|(rect, _)| rect.contains(p))
                {
                    if matches!(self,Self::Chart(a) if a.spike.is_some()) {
                        return (Captured, None);
                    }
                    if p.x >= rect.x + rect.width - 23. {
                        s.menu = if s.menu == Some(*i) { None } else { Some(*i) };
                        s.choice = 0;
                        return (Captured, Some(M::Pulse));
                    }
                    if s.menu.take().is_some() {
                        return (Captured,Some(M::Pulse));
                    }
                    if (4..8).contains(i)
                        && matches!(self,Self::Chart(a) if a.proxy.is_some() && a.spike.is_none())
                    {
                        return (Captured, Some(M::ListenSolo(*i, false)));
                    }
                    hits = 1 << *i;
                } else {
                    if !s.multi
                        && matches!(self,Self::Chart(a) if a.proxy.is_none())
                        && let Some((_, _, v)) = s
                            .samples
                            .borrow()
                            .iter()
                            .filter(|(pt, i, v)| {
                                *i >= 8 && v.onset.is_some() && p.distance(*pt) <= 8.
                            })
                            .min_by(|a, b| p.distance(a.0).total_cmp(&p.distance(b.0)))
                    {
                        s.menu = None;
                        return (Captured, Some(M::ListenSpike(v.onset)));
                    }
                    for (pt, i, _) in s.samples.borrow().iter() {
                        if p.distance(*pt) <= 7. {
                            hits |= 1 << i;
                        }
                    }
                }
                s.menu = None;
                if matches!(self,Self::Chart(a) if a.proxy.is_some() || a.spike.is_some()) {
                    return (Captured, Some(M::Pulse));
                }
                s.choice = if hits.count_ones() > 1 { hits } else { 0 };
                if hits.count_ones() == 1 {
                    return (
                        Captured,
                        Some(M::ListenSolo(hits.trailing_zeros() as usize, s.multi)),
                    );
                }
                return (Captured, Some(M::Pulse));
            }
            if matches!(e, canvas::Event::Mouse(mouse::Event::CursorMoved { .. })) {
                return (Ignored, Some(M::Pulse));
            }
        }
        (Ignored, None)
    }
    fn draw(
        &self,
        s: &Hover,
        renderer: &Renderer,
        _: &Theme,
        b: Rectangle,
        c: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut f = canvas::Frame::new(renderer, b.size());
        let Self::Chart(a) = self else {
            let tint = if c.is_over(b) { COLORS[1] } else { SUB };
            for n in [5., 11., 17.] {
                f.stroke(
                    &canvas::Path::line(Point::new(3., 26. - n), Point::new(3. + n, 26.)),
                    canvas::Stroke::default()
                        .with_color(tint)
                        .with_width(2.)
                        .with_line_cap(canvas::LineCap::Round),
                );
            }
            return vec![f.into_geometry()];
        };
        let m = &a.monitor;
        let label =
            |f: &mut canvas::Frame, txt: String, x: f32, y: f32, color: Color, size: f32| {
                f.fill_text(canvas::Text {
                    shaping: Shaping::Advanced,
                    content: translate(txt).into_owned(),
                    position: Point::new(x, y),
                    color,
                    font: crate::UI_FONT,
                    size: size.into(),
                    ..Default::default()
                });
            };
        let left = 12.;
        let w = (b.width - left - 134.).max(5.);
        let h = b.height - 67.;
        let line = |f: &mut canvas::Frame, p: Point, q: Point, color: Color, width: f32| {
            // A single axis-aligned stroke has empty bounds on the software renderer.
            if p.x == q.x || p.y == q.y {
                f.fill_rectangle(
                    Point::new(p.x.min(q.x) - width / 2., p.y.min(q.y) - width / 2.),
                    Size::new((p.x - q.x).abs().max(width), (p.y - q.y).abs().max(width)),
                    color,
                );
                return;
            }
            f.stroke(
                &canvas::Path::line(p, q),
                canvas::Stroke::default()
                    .with_color(color)
                    .with_width(width),
            );
        };
        let count = 4 + m.voices.load(Ordering::Acquire);
        let detected = m.detected.load(Ordering::Acquire);
        let name = |i| {
            if i == 0 && a.tracking {
                "Unresolved"
            } else {
                NAMES[i]
            }
        };
        // Fit always represents the entire selected interval. Playback and
        // the analysis frontier travel over this same stationary time axis.
        let full = (a.end - a.start).max(1);
        let span = ((full as f64 / f64::from(a.zoom)).round() as i64).clamp(1, full);
        let begin = a.start
            + ((f64::from(a.zoom_origin.x) * full as f64).round() as i64).clamp(0, full - span);
        let x = |tick: i64| left + w * ((tick - begin) as f64 / span as f64) as f32;
        let relative = a.scrub.map(|v|v.0)
            .or_else(||m.seek_to.load(Ordering::Acquire).checked_sub(1).map(|v|v as i64))
            .unwrap_or_else(||m.position.load(Ordering::Acquire) as i64);
        let played = a
            .spike
            .as_ref()
            .filter(|_| a.proxy.is_none())
            .map_or(a.start, |v| v.at)
            + relative;
        let mut current = None;
        let mut data = Vec::new();
        if let Ok(history) = m.history.lock() {
            let head = history.partition_point(|p| p.0 <= played);
            current = head.checked_sub(1).map(|j| history[j].1);
            let first = history.partition_point(|p| p.0 < begin);
            if first != 0 {
                data.push(history[first - 1]);
            }
            let stop = history.partition_point(|p| p.0 < begin + span);
            // Retain a peak per source per pixel, including short isolated
            // onsets. Bound the paths and hover targets even on long tracks.
            let stride = (stop - first).div_ceil((w * 2.).ceil() as usize).max(1);
            for j in (first..stop).step_by(stride) {
                let (tick, mut values) = history[j];
                for (_, block) in history.range(j + 1..(j + stride).min(stop)) {
                    for (best, candidate) in values.iter_mut().zip(block) {
                        if candidate.hz > 0.
                            && (best.hz <= 0.
                                || best.saved_off && !candidate.saved_off
                                || best.saved_off == candidate.saved_off && candidate.db > best.db)
                        {
                            *best = *candidate;
                        }
                    }
                }
                // Include the last measured instant even when the final
                // pixel contains multiple analysis blocks.
                let last = (j + stride).min(stop) - 1;
                data.push((
                    if last + 1 == stop && j != first {
                        history[last].0
                    } else {
                        tick
                    },
                    values,
                ));
            }
        }
        let grid = iced::color!(0x303337);
        let rows = count + (detected & 0x700).count_ones() as usize;
        let slot_h = h / rows as f32;
        for row in 0..=rows {
            let at = 12. + row as f32 * slot_h;
            line(
                &mut f,
                Point::new(left, at),
                Point::new(left + w, at),
                grid,
                1.,
            );
        }
        let ticks = (w / if span >= 48000 * 60 { 70. } else { 48. }).clamp(2., 12.) as i64;
        let millis = span < 48000;
        let clock_axis = span >= 48000 * 60;
        for i in 0..=ticks {
            let at = left + w * i as f32 / ticks as f32;
            line(
                &mut f,
                Point::new(at, 12.),
                Point::new(at, h + 12.),
                grid,
                1.,
            );
            let elapsed = (begin - a.start) + (span as i128 * i as i128 / ticks as i128) as i64;
            let value = if clock_axis && i == ticks && elapsed % 48000 != 0 && w > 300. {
                format!(
                    "{}.{:03}",
                    clock((elapsed / 48) as u64),
                    elapsed / 48 % 1000
                )
            } else if clock_axis {
                clock((elapsed / 48) as u64)
            } else if millis {
                format!("{:.0}", (elapsed - (begin - a.start)) as f64 / 48.)
            } else {
                format!("{:.1}", elapsed as f64 / 48000.)
            };
            let len = value.len() as f32 * 5.5;
            label(
                &mut f,
                value,
                (at - len / 2.).clamp(2., (left + w - len + 6.).max(2.)),
                h + 15.,
                SUB,
                10.,
            );
        }
        let axis = if millis {
            "Time from view start (ms)"
        } else if clock_axis {
            "Elapsed time"
        } else {
            "Time (s)"
        };
        label(
            &mut f,
            axis.into(),
            (left + w * 0.5 - axis.len() as f32 * 2.65).max(0.),
            h + 29.,
            INK,
            11.,
        );
        line(
            &mut f,
            Point::new(left, 12.),
            Point::new(left, h + 12.),
            SUB,
            1.,
        );
        line(
            &mut f,
            Point::new(left, h + 12.),
            Point::new(left + w, h + 12.),
            SUB,
            1.,
        );
        if let Some(event) = &a.spike
            && let Some((_, stop, _)) = event.blocks.last()
        {
            let l = x(event.at).max(left);
            let r = x(*stop).min(left + w);
            if r > l {
                let tint = COLORS[event.slot];
                f.fill_rectangle(
                    Point::new(l, 12.),
                    Size::new((r - l).max(2.), h),
                    tint.scale_alpha(0.22),
                );
                line(&mut f, Point::new(l, 12.), Point::new(l, h + 12.), tint, 1.);
            }
        }
        let mut labels = s.labels.borrow_mut();
        labels.clear();
        let mut hits = s.samples.borrow_mut();
        hits.clear();
        let mut status = "Frequency by source".to_owned();
        let mut resumed = None;
        s.buttons.set(None);
        let playing=m.playing.load(Ordering::Acquire) && m.ready.load(Ordering::Acquire)
            && !m.buffering.load(Ordering::Acquire) && m.seek_to.load(Ordering::Acquire)==0;
        let first = a.snip_map.partition_point(|&(t, _)| t <= begin).saturating_sub(1);
        let show_snips=!a.compare && a.spike.is_none();
        // Draw order is stable as voices appear. Use these exact rectangles
        // for hit testing so a new voice never shifts an in-flight click.
        for (row, i) in [3, 7, 6, 5, 4, 0, 1, 2, 8, 9, 10]
            .into_iter()
            .filter(|&i| i < count || i >= 8 && detected & (1 << i) != 0)
            .enumerate()
        {
            let removed = a.proxy.is_some_and(|(_, mask)| mask & (1 << i) != 0);
            let tint = if i == 0 && !a.tracking {
                COLORS[4]
            } else {
                COLORS[i]
            };
            // Each label, stroke, uncertainty band and pause marker uses
            // its own padded lane. Keep Hz and dBFS unmodified for inspection.
            let top = 12. + row as f32 * slot_h;
            let pad = 8f32.min(slot_h * 0.25);
            let y = |hz: f32| {
                top + pad
                    + (slot_h - pad * 2.) * (8000. / hz.clamp(60., 8000.)).ln()
                        / (8000f32 / 60.).ln()
            };
            let rect = Rectangle {
                x: b.width - 127.,
                y: top,
                width: 127.,
                height: slot_h,
            };
            let hover = c.position_in(b).is_some_and(|p| rect.contains(p));
            labels.push((rect, i));
            // Only shade the selected lane. Clip both marks and staged cuts to the viewport.
            if show_snips {
                for pair in a.snip_map[first..].windows(2).take_while(|p| p[0].0 < begin + span) {
                    if pair[0].1 & (1 << i) == 0 { continue; }
                    let l = x(pair[0].0.max(begin));
                    let r = x(pair[1].0.min(begin + span));
                    if l < r {
                        f.fill_rectangle(Point::new(l, top), Size::new(r-l, slot_h), COLORS[5].scale_alpha(0.17));
                        line(&mut f, Point::new(l, top + slot_h*0.5), Point::new(r, top + slot_h*0.5), COLORS[5], 1.);
                    }
                }
            }
            if let Some((slot, lo, hi)) = a.marked && slot == i && hi > begin && lo < begin + span {
                let l = x(lo.max(begin));
                let r = x(hi.min(begin+span));
                let gold = iced::color!(0xffdf3d);
                f.fill_rectangle(Point::new(l, top), Size::new((r-l).max(1.), slot_h), gold.scale_alpha(0.22));
                for edge in [l,r] {
                    line(&mut f, Point::new(edge, top), Point::new(edge, top+slot_h), gold, 2.);
                }
            }
            let active = if let Some(event) = &a.spike {
                a.proxy.is_some() || event.slot == i
            } else {
                a.compare || !a.muted[i] && a.gains[i] > 0
            };
            let color = tint.scale_alpha(if active || hover { 1. } else { 0.78 });
            let mut previous: Option<Point> = None;
            let mut last_y = None;
            let mut last_time = None;
            let mut dot = 0.;
            let mut band = 0.;
            // Submit one polyline and one uncertainty path per component.
            // Isolated dots remain separate from voiced intervals.
            let mut bands = canvas::path::Builder::new();
            let mut trace = canvas::path::Builder::new();
            let mut boundary = first;
            for &(time, ref values) in &data {
                let v = values[i];
                while a.snip_map.get(boundary+1).is_some_and(|p|p.0<=time) {
                    boundary+=1;
                }
                if show_snips && a.snip_map.get(boundary).is_some_and(|&(t,mask)|t<=time && mask&(1<<i)!=0) {
                    previous = None;
                    last_y = None;
                    last_time = None;
                    continue;
                }
                // Keep the Restore menu available. Discard removed geometry
                // before drawing, including bands, pause dots and hit targets.
                if (!a.compare
                    && removed
                    && (a.spike.is_none() || v.onset == a.spike.as_ref().map(|s| s.at)))
                    || (a.proxy.is_some() || a.mixed_regions && !a.compare) && v.saved_off
                    || a.proxy.is_none() && a.spike.as_ref().is_some_and(|s| v.onset != Some(s.at))
                {
                    previous = None;
                    last_y = None;
                    last_time = None;
                    continue;
                }
                if (8..10).contains(&i)
                    && (v.hz <= 0.
                        || a.tuning[1] == 0
                        || u16::from(v.strength) + u16::from(a.tuning[1]) < 100)
                {
                    previous = None;
                    continue;
                }
                if time > begin + span {
                    break;
                }
                let xx = x(time);
                if time < begin {
                    if v.hz > 0. {
                        last_time = Some(time);
                        last_y = Some(y(v.hz));
                    }
                    previous = None;
                    continue;
                }
                if v.hz <= 0. {
                    if let Some(last) = last_y
                        && (i >= 4 || time - last_time.unwrap_or(time) <= 72000)
                        && xx - dot > 5.
                    {
                        f.fill(
                            &canvas::Path::circle(Point::new(xx, last), 1.),
                            color.scale_alpha(0.65),
                        );
                        hits.push((Point::new(xx, last), i, v));
                        dot = xx;
                    }
                    previous = None;
                    continue;
                }
                let point = Point::new(xx, y(v.hz));
                if xx - band >= 1.5 {
                    bands.move_to(Point::new(xx, y(v.high).clamp(12., h + 12.)));
                    bands.line_to(Point::new(xx, y(v.low).clamp(12., h + 12.)));
                    band = xx;
                }
                if let Some(prev) = previous {
                    trace.line_to(point);
                    // Include the actual line between sparse observations.
                    let steps = (prev.distance(point) / 5.).ceil() as usize;
                    for k in 1..steps {
                        hits.push((prev + (point - prev) * (k as f32 / steps as f32), i, v));
                    }
                } else {
                    if (4..8).contains(&i)
                        && last_time.is_some_and(|last| time - last > 9600)
                        && active
                    {
                        resumed = Some((point, i));
                    }
                    trace.move_to(point);
                    f.fill(
                        &canvas::Path::circle(point, if (8..10).contains(&i) { 3.6 } else { 1.65 }),
                        color,
                    );
                }
                last_time = Some(time);
                hits.push((point, i, v));
                previous = Some(point);
                last_y = Some(point.y);
                dot = xx;
            }
            f.stroke(
                &bands.build(),
                canvas::Stroke::default()
                    .with_color(color.scale_alpha(0.085))
                    .with_width(1.5),
            );
            let trace = trace.build();
            if active || hover {
                f.stroke(
                    &trace,
                    canvas::Stroke::default()
                        .with_color(tint.scale_alpha(0.115))
                        .with_width(8.),
                );
            }
            f.stroke(
                &trace,
                canvas::Stroke::default()
                    .with_color(color)
                    .with_width(if active { 2.2 } else { 1.4 }),
            );
            let summary = (4..8)
                .contains(&i)
                .then(|| m.voice_stats.get().map(|stats| stats[i - 4]))
                .flatten();
            let yy = rect.y + slot_h * 0.5 - if summary.is_some() { 21. } else { 13. };
            let xx = rect.x + 6.;
            if hover || s.choice & (1 << i) != 0 {
                f.fill_rectangle(rect.position(), rect.size(), tint.scale_alpha(0.12));
            }
            if a.spike.is_none() {
                for offset in [-5., 0., 5.] {
                    f.fill(
                        &canvas::Path::circle(
                            Point::new(b.width - 11., rect.center_y() + offset),
                            1.5,
                        ),
                        if hover || s.menu == Some(i) {
                            Color::WHITE
                        } else {
                            SUB
                        },
                    );
                }
            }
            if a.spike.is_none() && s.menu == Some(i) {
                // Keep all actions in the same lane, including at compact heights.
                let height=28f32.min((slot_h-2.).max(14.));
                let buttons=std::array::from_fn(|k| Rectangle {
                    x: if removed && k<2 {-200.}else{rect.x+3.-(2-k) as f32*74.},
                    y: rect.center_y()-height/2.,
                    width: if k==2 {100.}else{70.}, height,
                });
                s.buttons.set(Some((i,buttons)));
                continue;
            }
            if i >= 4 && m.dominant.load(Ordering::Acquire) == i {
                f.fill(
                    &canvas::Path::circle(Point::new(xx + 5., yy + 6.), 4.5),
                    color,
                );
            } else {
                line(
                    &mut f,
                    Point::new(xx, yy + 6.),
                    Point::new(xx + 10., yy + 6.),
                    color,
                    3.,
                );
            }
            label(
                &mut f,
                name(i).into(),
                xx + 16.,
                yy,
                if active || hover { INK } else { SUB },
                12.,
            );
            if let Some((times, ticks, score)) = summary {
                label(
                    &mut f,
                    format!("{times}× · {:.2} s", ticks as f64 / 48000.),
                    xx + 16.,
                    yy + 29.,
                    SUB,
                    10.,
                );
                if hover && s.menu.is_none() {
                    let relation = if m.dominant.load(Ordering::Acquire) == i {
                        "Dominant voice".to_owned()
                    } else {
                        format!("Similarity to dominant voice {score:.2}")
                    };
                    status = format!(
                        "{relation} · {times} turns · {:.2} s before filtering",
                        ticks as f64 / 48000.
                    );
                }
            }
            let state = if s.choice & (1 << i) != 0 {
                "Choose"
            } else if removed && !a.compare {
                if a.spike.is_some() {
                    "One removed"
                } else {
                    "Removed"
                }
            } else if (a.proxy.is_some() || a.mixed_regions && !a.compare)
                && current.is_some_and(|p| p[i].saved_off)
            {
                "Saved mute"
            } else if i == 10 && a.tuning[0] == 0 {
                "Isolation off"
            } else if !active {
                "Muted"
            } else if !a.compare
                && current.and_then(|p| p[i].similarity).is_some_and(|score| {
                    score * 100.
                        < f32::from(
                            m.cutoff
                                .load(Ordering::Acquire)
                                .max(45 + a.tuning[0].saturating_sub(50) * 3 / 5),
                        )
                })
            {
                "Below cutoff"
            } else if current.is_none_or(|p| p[i].hz <= 0.) {
                if (4..8).contains(&i) {
                    "Retained"
                } else {
                    "Quiet"
                }
            } else if a.compare {
                "Original"
            } else if playing {
                "Playing"
            } else {
                "Selected"
            };
            if state == "Playing" {
                let badge = canvas::Path::rounded_rectangle(
                    Point::new(xx + 14., yy + 14.),
                    Size::new(51., 15.),
                    8.into(),
                );
                f.stroke(
                    &badge,
                    canvas::Stroke::default().with_width(1.).with_color(color),
                );
            }
            label(
                &mut f,
                state.into(),
                xx + if state == "Playing" { 22. } else { 16. },
                yy + 15.,
                if active || hover { color } else { SUB },
                10.5,
            );
        }
        if let Some((point, i)) = resumed {
            f.fill(&canvas::Path::circle(point, 3.5), COLORS[i]);
            if w > 200. && slot_h >= 64. {
                let origin = Point::new(
                    (point.x - 48.).clamp(left, left + w - 110.),
                    if (point.y - 12.) % slot_h > 32. {
                        point.y - 29.
                    } else {
                        point.y + 12.
                    },
                );
                line(
                    &mut f,
                    point,
                    Point::new(origin.x + 48., origin.y + 9.),
                    COLORS[i],
                    1.,
                );
                f.fill_rectangle(origin, Size::new(110., 17.), iced::color!(0x111315));
                label(
                    &mut f,
                    format!("{} resumed", name(i)),
                    origin.x + 3.,
                    origin.y + 2.,
                    COLORS[i],
                    10.,
                );
            }
        }
        let analyzed = (a.start + m.analyzed.load(Ordering::Acquire) as i64).min(a.end);
        let edge = x(analyzed);
        if analyzed > played && (left..=left + w).contains(&edge) {
            line(
                &mut f,
                Point::new(edge, 12.),
                Point::new(edge, h + 12.),
                COLORS[1].scale_alpha(0.65),
                1.,
            );
            f.fill(&canvas::Path::circle(Point::new(edge, 12.), 2.5), COLORS[1]);
        }
        let head = x(played);
        s.head.set(None);
        if head >= left && head <= left + w {
            if !a.done && m.ready.load(Ordering::Acquire) && !m.finish_mix.load(Ordering::Acquire) {
                s.head.set(Some((head,relative)));
                f.fill(&canvas::Path::circle(Point::new(head,12.),4.),Color::WHITE);
            }
            line(
                &mut f,
                Point::new(head, 10.),
                Point::new(head, h + 13.),
                Color::WHITE.scale_alpha(0.8),
                1.,
            );
        }
        if s.menu.is_none() && s.drag.is_none() && let Some(p) = c.position_in(b)
            && let Some((point, i, v)) = hits.iter().min_by(|l, r| {
                let priority = |q: Point, i: usize| {
                    if (8..10).contains(&i) && p.distance(q) <= 8. {
                        0
                    } else {
                        1
                    }
                };
                priority(l.0, l.1)
                    .cmp(&priority(r.0, r.1))
                    .then_with(|| p.distance(l.0).total_cmp(&p.distance(r.0)))
            })
            && p.distance(*point) < 10.
        {
            f.fill(&canvas::Path::circle(*point, 5.), Color::WHITE);
            f.fill(
                &canvas::Path::circle(*point, 3.5),
                if *i == 0 && !a.tracking {
                    COLORS[4]
                } else {
                    COLORS[*i]
                },
            );
            status = if v.onset.is_some() {
                format!(
                    "{} · {:.0} Hz · {:.1} dBFS · Click to hear this event",
                    name(*i),
                    v.hz,
                    v.db
                )
            } else if *i == 10 && v.hz > 0. {
                format!(
                    "Residual noise · {:.0} Hz · {:.1} dBFS at full isolation",
                    v.hz, v.db
                )
            } else if v.hz <= 0. {
                format!(
                    "{} · Quiet · Dots show the last measured position",
                    name(*i)
                )
            } else {
                let score = v
                    .similarity
                    .map_or(String::new(), |s| format!(" · Match {s:.2}"));
                format!(
                    "{} · {:.0} Hz · {:.0}–{:.0} Hz · {:.1} dBFS{score}",
                    name(*i),
                    v.hz,
                    v.low,
                    v.high,
                    v.db
                )
            };
        } else if labels.iter().any(|(r, i)| {
            (4..8).contains(i)
                && m.voice_stats.get().is_some()
                && c.position_in(b).is_some_and(|p| r.contains(p))
        }) {
            // Keep the hovered voice summary visible instead of the clock.
        } else if !data.is_empty() {
            let time = |tick: i64| format!("{}.{:03}", clock((tick / 48) as u64), tick / 48 % 1000);
            status = format!("From {}   ·   Dots mark pauses", time(begin));
            if b.width > 470. {
                label(
                    &mut f,
                    format!("Playhead {}", time(played)),
                    b.width - 236.,
                    b.height - 17.,
                    Color::WHITE,
                    10.5,
                );
                label(
                    &mut f,
                    format!("Analyzed {}", time(analyzed)),
                    b.width - 117.,
                    b.height - 17.,
                    COLORS[1],
                    10.5,
                );
            }
        } else {
            status.push_str("   ·   Waiting for audio");
        }
        if s.choice != 0 {
            status = "Traces overlap. Choose a highlighted label.".into();
        }
        if let Some((i,buttons))=s.buttons.get() {
            let removed=a.proxy.is_some_and(|(_,mask)| mask&(1<<i)!=0);
            let active=a.compare || !a.muted[i] && a.gains[i]>0;
            let solo=active && !a.compare && (0..11).all(|j|j==i || a.muted[j] || a.gains[j]==0);
            let actions=[
                ("Mute", if !active {COLORS[2]}else{INK}),
                ("Play", if solo && playing {COLORS[4]}else{INK}),
                if removed {("Restore",COLORS[4])} else {("Delete",iced::color!(0xff9a9a))},
            ];
            for (k,(rect,(title,color))) in buttons.into_iter().zip(actions).enumerate() {
                if removed && k<2 {continue;}
                let hovered=c.position_in(b).is_some_and(|p|rect.contains(p));
                f.fill(&canvas::Path::rounded_rectangle(rect.position(),rect.size(),6.into()),
                    if hovered {iced::color!(0x305470)}else{iced::color!(0x233b50)});
                f.fill_text(canvas::Text {
                    shaping: Shaping::Advanced,
                    content:translate(title).into_owned(),position:rect.center(),color,font:crate::UI_FONT,
                    horizontal_alignment:iced::alignment::Horizontal::Center,
                    vertical_alignment:iced::alignment::Vertical::Center,
                    size:13.into(),..Default::default()
                });
            }
        }
        label(&mut f, status, 6., b.height - 17., INK, 10.5);
        vec![f.into_geometry()]
    }
}
