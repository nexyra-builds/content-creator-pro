//! CC-45 / CC-48 / CC-49 / CC-58 / CC-133. Performance tab body.
//! The settings shell supplies logical bounds and scrolling.
use super::*;
use iced::widget::column;

pub(super) fn performance_page(e: &Editor, width: f32, height: f32) -> El<'_> {
    use creator_analysis::{PROFILE_LEVELS, Profile};
    use creator_resources::Mode;
    use std::fmt::Write as _;
    let f = &e.perf;
    let draft = f.draft;
    let action = M::Performance;
    let red = e.appearance.active.red_light;
    let dark = red || e.appearance.active.ultra_dark;
    let ink = if red { RED_INK } else { e.appearance.active.ink.color() };
    let tone = |normal| if red && normal == CYAN { iced::color!(0xef8480) }
        else if dark { ink } else { normal };

    // Use the space left after accessibility zoom. Move whole cards to
    // their own rows before labels or sliders would lose usable width.
    let wide = width >= 890.;
    let gap = (width * 0.018).clamp(12., 24.);
    let pad = (width * 0.02).clamp(12., 24.);
    let right_w = if wide {
        (width * 0.38).max(402.)
    } else {
        width
    };
    let left_w = if wide { width - right_w - gap } else { width };
    let left_inner = left_w - 2. * pad;
    let right_inner = right_w - 2. * pad;
    let axis_w = 58.;
    let graph_w = (left_inner - axis_w - 5.).max(1.);
    let graph_h = (height * 0.38)
        .clamp(170., 330.)
        .min((graph_w * 0.68).max(145.));
    let pair = |left: El<'static>, right: El<'static>, stack: bool| -> El<'static> {
        if stack {
            column![left, right].spacing(5).width(Fill).into()
        } else {
            row![left, horizontal_space(), right]
                .spacing(6)
                .align_y(Center)
                .into()
        }
    };
    let mut page = column![
        text("Tune performance").size((width * 0.028).clamp(24., 32.)),
        text("Move the slider to compare speed and resource use. You can change these settings anytime.")
            .size(14).color(tone(SUB))
    ].width(width).spacing(9);
    if let Some(snapshot) = &f.config {
        let hw = &snapshot.hw;
        let budget = hw.budget(&draft);
        let gib = |b: u64| b as f64 / 1073741824.;
        let profiles = f.profiles();
        let points = &profiles[..profiles.len().min(PROFILE_LEVELS.len())];
        let current = profiles.iter().find(|p| p.settings == draft);
        let measuring = f.measuring.is_some() && current.is_none();
        let ratio = |p: &Profile| p.baseline_ns as f64 / p.elapsed_ns as f64;
        // Pick the lowest joint budget within 5% of peak measured throughput.
        // The optional custom sample is displayed but is not a slider stop.
        let peak = points.iter().map(ratio).fold(0.0f64, f64::max);
        let target = points.iter().find(|p| ratio(p) >= peak * 0.95);
        let matched = target.is_some_and(|p| p.settings == draft);
        let custom =
            draft.cpu_percent != draft.ram_percent || !PROFILE_LEVELS.contains(&draft.cpu_percent);
        let speed = |n: f64| {
            if n < 0.1 {
                format!("{n:.3}×")
            } else {
                format!("{n:.2}×")
            }
        };
        let value = current
            .map(|p| speed(ratio(p)))
            .unwrap_or_else(|| "—".into());
        let label = if measuring {
            "Measuring…"
        } else if current.is_some() {
            "vs one CPU worker"
        } else {
            "Not measured"
        };
        let compact = left_inner < 340.;
        let status = pair(
            column![
                text("Scene analysis").size(20),
                hint("Local 32-frame workload")
            ]
            .spacing(5)
            .into(),
            column![text(value).size(29).color(tone(CYAN)), hint(label)]
                .spacing(1)
                .align_x(if compact {
                    iced::alignment::Horizontal::Left
                } else {
                    iced::alignment::Horizontal::Right
                })
                .into(),
            compact,
        );
        // CC-48 / CC-58. SVG contains only paths and numeric coordinates.
        // All text, controls and hit positions stay in native layout space.
        let w = graph_w;
        let h = graph_h;
        let x = move |pct: f32| 10. + ((pct - 20.) / 80.).clamp(0., 1.) * (w - 20.);
        let ceiling = (peak.max(1.) * 2.).ceil() as f32 / 2.;
        let y = move |v: f64| h - 14. - v as f32 / ceiling * (h - 36.);
        // CC-58.04–06. Keep the measured curve, grid and recommendation
        // raster stable across direct manipulation of all three sliders.
        let chart_key = (
            w.to_bits(),
            h.to_bits(),
            dark,
            red,
            points
                .iter()
                .map(|p| (p.settings.cpu_percent, ratio(p).to_bits()))
                .collect::<Vec<_>>(),
        );
        let plot = w::lazy(chart_key, move |_| {
            let mut chart = format!(
                r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"##
            );
            let (grid, accent, area, stroke, dot, dot_edge, marker) = if red {
                ("#642326", "#ef8480", "#32191c", "#bf4142", "#000000", "#ef8480", "#121518")
            } else if dark {
                (
                    "#414141", "#FFFFFF", "#000000", "#CCCCCC", "#101010", "#EDEDED", "#000000",
                )
            } else {
                chart.push_str(r##"<defs><linearGradient id="curve"><stop stop-color="#647bff"/><stop offset="1" stop-color="#43e4ef"/></linearGradient><linearGradient id="fill" x2="0" y2="1"><stop stop-color="#26ccef" stop-opacity=".27"/><stop offset="1" stop-color="#1583f4" stop-opacity=".02"/></linearGradient></defs>"##);
                (
                    "#325168",
                    "#43e4ef",
                    "url(#fill)",
                    "url(#curve)",
                    "#0d2030",
                    "#70caef",
                    "#0a3443",
                )
            };
            for n in 0..=4 {
                let gy = y(f64::from(ceiling) * (n as f64 / 4.));
                let _ = write!(
                    chart,
                    r##"<path d="M10 {gy}H{}" stroke="{grid}" stroke-dasharray="4 6"/>"##,
                    w - 10.
                );
            }
            if let Some(p) = target {
                let tx = x(p.settings.cpu_percent as f32);
                let ty = y(ratio(p));
                let _ = write!(
                    chart,
                    r##"<rect x="{}" width="38" height="{h}" rx="10" fill="{accent}" opacity=".075"/><path d="M{tx} {ty}V{h}" stroke="{accent}" stroke-dasharray="4 5"/>"##,
                    tx - 19.
                );
                let mut curve = String::new();
                for (i, point) in points.iter().enumerate() {
                    let _ = write!(
                        curve,
                        "{}{} {} ",
                        if i == 0 { 'M' } else { 'L' },
                        x(point.settings.cpu_percent as f32),
                        y(ratio(point))
                    );
                }
                let _ = write!(
                    chart,
                    r##"<path d="{curve}V{}H10Z" fill="{area}"/><path d="{curve}" fill="none" stroke="{stroke}" stroke-width="3.4" stroke-linejoin="round"/>"##,
                    h - 14.
                );
                for point in points {
                    let _ = write!(
                        chart,
                        r##"<circle cx="{}" cy="{}" r="4.5" fill="{dot}" stroke="{dot_edge}" stroke-width="2"/>"##,
                        x(point.settings.cpu_percent as f32),
                        y(ratio(point))
                    );
                }
                let _ = write!(
                    chart,
                    r##"<circle cx="{tx}" cy="{ty}" r="9" fill="{marker}" stroke="{accent}" stroke-width="2"/><circle cx="{tx}" cy="{ty}" r="3.5" fill="{accent}"/>"##
                );
            }
            chart.push_str("</svg>");
            svg(svg::Handle::from_memory(chart.into_bytes()))
                .width(w)
                .height(h)
                .content_fit(iced::ContentFit::Fill)
        });
        // CC-58.04. A custom draft has no synthetic speedup. Draw only the
        // two narrow guide regions at the measured position, with the same
        // dash phase and clipping as the chart. No input or timer lives here.
        let marker = target
            .and(current)
            .filter(|_| !custom)
            .map(|point| (x(point.settings.cpu_percent as f32), y(ratio(point))));
        let guide = |vertical: bool| {
            let key = (
                w.to_bits(),
                h.to_bits(),
                vertical,
                marker.map(|(cx, cy)| (cx.to_bits(), cy.to_bits())),
            );
            w::lazy(key, move |_| -> El<'static> {
                let Some((cx, cy)) = marker else {
                    return Space::new(0, 0).into();
                };
                let split = (cx - 15.).clamp(0., w);
                let (left, top, width, height) = if vertical {
                    let top = (cy - 15.).max(0.);
                    (split, top, (cx + 15.).min(w) - split, h - top)
                } else {
                    if split <= 10. {
                        return Space::new(0, 0).into();
                    }
                    (0., cy - 2., split, 4.)
                };
                let mut path = format!(
                    r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="{left} {top} {width} {height}"><path d="M10 {cy}H{cx}V{h}" fill="none" stroke="white" stroke-dasharray="4 5" opacity=".74"/>"##
                );
                if vertical {
                    let _ = write!(
                        path,
                        r##"<g transform="translate({cx} {cy})" fill="none" stroke="white" stroke-width="1.7"><circle r="9"/><path d="M-14 0H-5M5 0H14M0 -14V-5M0 5V14"/></g>"##
                    );
                }
                path.push_str("</svg>");
                let stroke = svg(svg::Handle::from_memory(path.into_bytes()))
                    .width(width)
                    .height(height)
                    .content_fit(iced::ContentFit::Fill);
                container(stroke)
                    .padding(iced::Padding::new(0.).left(left).top(top))
                    .into()
            })
        };
        // Keep the layer count stable at the left endpoint and on custom
        // budgets so changing a guide cannot invalidate unrelated controls.
        let plot = stack![plot, guide(false), guide(true)].width(w).height(h);
        let axis = column![
            hint(format!("{ceiling:.1}×")),
            vertical_space(),
            hint(format!("{:.2}×", ceiling / 2.)),
            vertical_space(),
            hint("0×")
        ]
        .height(h - 20.)
        .width(axis_w)
        .align_x(iced::alignment::Horizontal::Right);
        let graph = row![
            container(axis).padding(iced::Padding::new(0.).top(14.)),
            plot
        ]
        .spacing(5);
        let selected = ((draft.cpu_percent.clamp(20, 100) - 20 + 5) / 10).min(8);
        let slider = w::slider(0u8..=8, selected, |v| {
            M::Performance(Perf::Level(PROFILE_LEVELS[v as usize]))
        })
        .width(w)
        .height(39)
        .style(move |theme, s| {
            let mut a = w::slider::default(theme, s);
            a.rail.backgrounds = if red {
                (RED.into(), RED_EDGE.into())
            } else if dark {
                (ink.into(), iced::color!(0x444444).into())
            } else {
                (
                    blend(iced::color!(0x5980ff), CYAN),
                    iced::color!(0x2b4c64).into(),
                )
            };
            a.rail.width = 6.;
            a.handle.shape = w::slider::HandleShape::Circle { radius: 10. };
            a.handle.background = if red { RED_INK } else { Color::WHITE }.into();
            a.handle.border_color = if dark {
                Color::BLACK
            } else {
                iced::color!(0x5498fc)
            };
            a.handle.border_width = 3.;
            a
        });
        let guide = if custom {
            "Custom".to_owned()
        } else {
            format!("{}% budget", draft.cpu_percent)
        };
        let mut legends = row![hint("Lower usage"), horizontal_space()];
        let mut track = column![slider].width(w);
        if w < 310. {
            track = track.push(container(hint(guide)).center_x(Fill));
        } else {
            legends = legends.push(hint(guide)).push(horizontal_space());
        }
        track = track.push(legends.push(hint("Higher usage")));
        let measurement = current
            .map(|p| {
                format!(
                    "Batch time   {:.2} ms    /    CPU baseline   {:.2} ms",
                    p.elapsed_ns as f64 / 1e6,
                    p.baseline_ns as f64 / 1e6
                )
            })
            .unwrap_or_else(|| {
                if measuring {
                    "Measuring conversion and scene scores locally…".into()
                } else {
                    "Measure this configuration to see its speedup.".into()
                }
            });
        let chart_content = column![
                status,
                graph,
                container(track).align_right(Fill),
                Space::with_height(12.),
                container(
                    row![
                        glyph("Focus").width(18).height(18),
                        text(measurement).size(13)
                    ]
                    .align_y(Center)
                    .spacing(10)
                )
                .padding(12)
                .width(Fill)
                .style(quiet)
            ]
            .spacing(11)
            .width(Fill);
        // CC-49.05. Short, wide windows still need room for the complete
        // budget controls plus a usable details viewport. The zero-width
        // spacer supplies a minimum, while natural chart/text height can grow.
        let left = container(row![
            chart_content,
            Space::new(0, if wide { 520. } else { 0. }),
        ])
        .width(left_w)
        .padding(pad)
        .style(panel);

        // CC-45 / CC-133. Use real resource limits and a qualified route.
        // Availability, policy and the actual backend are separate facts.
        let route = current.map(|p| &p.route);
        let worker_count = current.map_or((budget.threads / 2).clamp(1, 32), |p| p.workers);
        let worker_caption = format!(
            "Up to {worker_count} {}",
            if worker_count == 1 {
                "worker"
            } else {
                "workers"
            }
        );
        let budget_style = move |ram: bool| {
            move |theme: &Theme, status| {
                let mut style = w::slider::default(theme, status);
                if red {
                    style.rail.backgrounds = (RED.into(), RED_EDGE.into());
                    style.handle.background = RED_INK.into();
                    style.handle.border_color = RED;
                } else if dark {
                    style.rail.backgrounds = (ink.into(), iced::color!(0x444444).into());
                    style.handle.background = Color::WHITE.into();
                    style.handle.border_color = Color::BLACK;
                } else if ram {
                    style.rail.backgrounds.0 = CYAN.into();
                    style.handle.background = CYAN.into();
                }
                style
            }
        };
        let cpu_bar = w::slider(1..=100, draft.cpu_percent, |n| M::Performance(Perf::CPU(n)))
            .height(26)
            .on_release(action(Perf::Measure))
            .style(budget_style(false));
        let ram_bar = w::slider(1..=100, draft.ram_percent, |n| M::Performance(Perf::Ram(n)))
            .height(26)
            .on_release(action(Perf::Measure))
            .style(budget_style(true));
        let metric = |name: &'static str, detail: String, percent: u8| {
            let mut summary = row![text(name).size(14), horizontal_space()]
                .align_y(Center)
                .spacing(8);
            let label = text(format!("{percent}%")).size(15).color(tone(CYAN));
            if right_inner < 342. {
                column![summary.push(label), hint(detail)].spacing(2)
            } else {
                summary = summary.push(hint(detail)).push(label);
                column![summary]
            }
        };
        let cpu = column![
            metric(
                "CPU budget",
                format!("{} of {} threads", budget.threads, hw.threads),
                draft.cpu_percent
            ),
            cpu_bar,
            hint("Fewer workers leave more CPU time for other apps.")
        ]
        .spacing(2);
        let ram = column![
            metric(
                "Memory limit",
                format!(
                    "{:.1} of {:.1} GiB",
                    gib(budget.requested_bytes),
                    gib(hw.total_bytes)
                ),
                draft.ram_percent
            ),
            ram_bar,
            hint(format!(
                "{:.1} GiB usable now   /   {:.0} MiB summary cache",
                gib(budget.memory_bytes),
                creator_analysis::cache_limit(budget) as f64 / 1048576.
            ))
        ]
        .spacing(2);
        let choice = |name, mode| {
            pill(
                name,
                action(Perf::Prefer(mode)),
                if draft.mode == mode { 2 } else { 1 },
            )
            .width(Fill)
        };
        let options = row![choice("Auto", Mode::Auto), choice("CPU only", Mode::Cpu)].spacing(6);
        // CC-133 / CC-140-sub-1. A scene-analysis result says nothing
        // about hardware video decoding. Report the two independently.
        let adapter = route.filter(|r| r.device_ns.is_some() && !measuring)
            .and_then(|r| r.device.as_deref())
            .and_then(|name| {
                if cfg!(all(target_arch="x86_64", any(target_os="linux", windows))) {
                    if name.starts_with("CUDA · ") { return Some("NVIDIA CUDA"); }
                    if name.starts_with("ROCm · ") { return Some("AMD ROCm"); }
                }
                (cfg!(all(target_arch="aarch64", target_os="macos"))
                    && name.starts_with("Apple silicon · MLX")).then_some("Apple MLX")
            });
        let modes: El<'static> = {
            let prefer = choice("Prefer device", Mode::Accelerated);
            if right_inner < 345. {
                column![options, prefer].spacing(6).into()
            } else {
                options.push(prefer).into()
            }
        };
        let mut device = column![hint(if measuring {
            "Checking scene scoring…"
        } else if draft.mode == Mode::Cpu {
            "CPU only. Switch to Auto to check compatible devices."
        } else if let Some(r) = route {
            r.reason.as_str()
        } else {
            "Waiting for device measurements."
        }.to_owned())].spacing(7);
        if let Some((_, preview)) = &f.proxy
            && let Ok(last) = preview.last_frame.try_lock()
            && let Some(label) = *last
        {
            device = device.push(hint(format!("Last scrub frame · {label}")));
        }
        if let Some(r) = route {
            if let Some(name) = &r.device {
                device = device.push(hint(name.clone()));
            }
            if let Some(ns) = r.device_ns {
                device = device.push(hint(format!(
                    "CPU {:.2} µs    /    Device {:.2} µs per score",
                    r.cpu_ns as f64 / 1e3,
                    ns as f64 / 1e3
                )));
            }
        }
        // CC-144. A cached report or a later calibration must never
        // masquerade as a new measurement on the current project.
        if let Some(last) = &f.last_analysis {
            if let Some(ms) = last.video_wall_ms {
                device = device.push(hint(format!(
                    "Last video analysis · {} · {:.2} s", last.selected, ms as f64 / 1e3
                )));
            }
            if let Some(ns) = last.warmup_ns {
                device = device.push(hint(format!("MLX warm-up · {:.2} ms", ns as f64 / 1e6)));
            }
            if let Some(bytes) = last.mlx_peak_bytes {
                device = device.push(hint(format!("MLX peak · {:.1} MiB", bytes as f64 / 1048576.)));
            }
            if let Some((start, end)) = last.battery_percent {
                device = device.push(hint(format!("System battery · {start}% → {end}%")));
            }
        }
        // CC-49.03 / .05 / CC-133.05. The first, intrinsic-height card sets
        // the wide row's height. Accelerator details keep a compact, bounded
        // viewport with their own scroll position and gutter; flexible space
        // above it anchors this box to the aligned card bottom.
        // Narrow/accessibility layouts keep both complete cards in the outer
        // page scroll while bounding the nested hardware list independently.
        let card_height = if wide { Fill } else { iced::Length::Shrink };
        let device_height = iced::Length::Fixed(if wide { 110. } else { 150. });
        let device = scroll_area(
            device.width(Fill).padding(iced::Padding::new(0.).right(10.)),
        )
        .id(scrollable::Id::new("performance-device-details"))
        .width(Fill)
        .height(device_height);
        let mut controls = column![
                pair(
                    text("Selected settings").size(19).into(),
                    text(worker_caption)
                        .size(13)
                        .color(tone(iced::color!(0xc798ff)))
                        .into(),
                    right_inner < 312.,
                ),
                cpu,
                ram,
                row![
                    text("Scene scoring").size(15),
                    horizontal_space(),
                    text(route.map_or("—", |r| if r.selected == "CPU" {
                        "CPU"
                    } else {
                        adapter.unwrap_or("Checking…")
                    }))
                    .size(14)
                    .color(tone(CYAN))
                ]
                .align_y(Center),
                modes,
                hint(match draft.mode {
                    Mode::Auto =>
                        "Auto adapts scene scoring and scrubbing to available hardware and measured speed.",
                    Mode::Cpu => "Use the CPU for scene analysis and scrubbing.",
                    Mode::Accelerated =>
                        "Use device scoring when available. Scrubbing can use the first ready frame from the CPU or video decoder.",
                }),
            ]
            .spacing(14.);
        if wide {
            controls = controls.push(vertical_space());
        }
        let right = container(controls
            .push(container(device).style(quiet).width(Fill).padding(13))
            .height(card_height))
        .width(right_w)
        .height(card_height)
        .padding(pad)
        .style(panel);
        page = page.push(Space::with_height(6.));
        if wide {
            // Row::push inherits Fill from the right card. Override that
            // propagation: the outer page scroll supplies unbounded height,
            // while this row must first measure the left card's finite height.
            page = page.push(row![left, right].spacing(gap).height(iced::Length::Shrink));
        } else {
            page = page.push(left).push(right);
        }
        let target_text = match target {
            Some(p) => format!(
                "Recommended target    {}   ·   {}% budget",
                speed(ratio(p)),
                p.settings.cpu_percent
            ),
            None if measuring => "Finding your target…".into(),
            None => "No measured target".into(),
        };
        let reason = match target {
            Some(_) => "Lowest budget within 5% of peak speed on this workload.".to_owned(),
            None => "You can still set your budgets manually or continue with the saved settings."
                .into(),
        };
        let summary = row![
            glyph("Focus").width(28).height(28),
            column![
                text(target_text).size(17).color(tone(CYAN)),
                text(reason).size(13)
            ]
            .width(Fill)
            .spacing(6),
        ]
        .spacing(15)
        .align_y(Center);
        let suggestion: El<'static> = if let Some(p) = target {
            let apply = pill(
                if matched {
                    "Target matched"
                } else {
                    "Match target"
                },
                action(Perf::Level(p.settings.cpu_percent)),
                if matched { 1 } else { 2 },
            )
            .height(42);
            if width < 710. {
                column![summary, apply.width(Fill)].spacing(12).into()
            } else {
                row![summary, apply.width(170)]
                    .spacing(15)
                    .align_y(Center)
                    .into()
            }
        } else {
            summary.into()
        };
        page = page.push(Space::with_height(4.)).push(
            container(suggestion)
                .width(Fill)
                .padding([17., pad])
                .style(move |_| {
                    if red {
                        face(SLATE, RED_EDGE, 18., 1.).color(ink)
                    } else if dark {
                        face(iced::color!(0x101010), iced::color!(0x333333), 18., 1.).color(ink)
                    } else {
                        face(iced::color!(0x0d293b), iced::color!(0x245567), 18., 1.)
                    }
                }),
        );
        if budget.pressure_limited {
            page = page.push(hint(
                "Other apps need memory. The available budget is lower than your requested limit.",
            ));
        }
        for warning in &hw.warnings {
            page = page.push(hint(warning.clone()));
        }
        if let Some(report) = &f.result {
            let out = &report.output;
            page = page.push(hint(format!(
                "Last clip   ·   {}   /   {}   /   {:.1} MiB cached",
                if out.hit {
                    "Cache hit"
                } else if out.report.parallel {
                    "Parallel streams"
                } else {
                    "Sequential streams"
                },
                out.report
                    .video
                    .as_ref()
                    .map_or("Audio", |v| v.pool.as_str()),
                out.cache_bytes as f64 / 1048576.
            )));
        }
    } else {
        page = page.push(hint("Checking this computer…"));
    }
    page.into()
}
