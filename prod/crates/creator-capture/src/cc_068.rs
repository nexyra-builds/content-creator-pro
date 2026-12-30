//! CC-68 · Implement X11 screen and window recording
//! Assignment: planning/tickets/CC-68.md
//! Prerequisites: CC-63, CC-65, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-68.04–05. A tip is local to the delivered picture, never an
/// unrestricted desktop coordinate. CC-74 owns shape and click collection.
pub struct X11Input {
    pub pointer: Option<[u32; 2]>,
    pub sprite: Option<(u32, [i32; 2])>,
    pub xfixes: bool,
    pub xinput2: bool,
}

/// CC-68 · Implement X11 screen and window recording
///
/// Capture X11 displays and selected windows with correctly scaled coordinates and a resilient resize path.
///
/// Users can move or obscure a recorded window and still identify the intended source and any loss of capture.
///
/// # Implementation checklist
/// - [ ] `CC-68.01` Probe MIT-SHM screen readback and XComposite individual-window support.
/// - [ ] `CC-68.02` Bind and release selected-window pixmaps safely.
/// - [ ] `CC-68.03` Rebind after resize and track monitor scaling and origins.
/// - [ ] `CC-68.04` Clip input and image coordinates to the selected region.
/// - [ ] `CC-68.05` Expose unavailable extensions and lost-window states.
/// - [ ] `CC-68.06` Verify optional region capture independently of later cropping.
///
/// # Required behavior and failure handling
/// Run 30 and 60 fps on a multi-display X11 desktop, resize an occluded window, remove a display and close the source. Confirm no unintended desktop substitution.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-68.01–06. The capture worker owns the returned session. Dropping it
/// closes its dedicated X connection, including the redirected window pixmap
/// and shared segment. Each call consumes only the explicitly granted source
/// and transfers ownership of the pixels to CC-65. The writer returns that
/// allocation to the next call. No device read runs on the window thread.
///
/// The picker must supply decimal XIDs: a RandR monitor-name atom for Display,
/// or a window XID for Window. The selection is local to the current X server.
/// `Ok(None)` means a geometry transition discarded the sample; the next
/// call rebinds without requiring a new grant. A terminal error closes the
/// session. The worker schedules reads. The host timestamp marks completion
/// of readback relative to the take origin. Pass a source-local native region
/// [x, y, width, height] to restrict acquisition before the editor crop.
/// The returned scale is the uniform RandR scanout transform. Root pixels
/// already have their display orientation. SDR assumes sRGB.
#[allow(clippy::type_complexity, unused_variables)]
pub fn open_x11_drawable(
    ctx: &TaskContext,
    request: &CaptureConfig,
    grant: &CaptureGrant,
    budget: ResourceBudget,
    stream_index: u32,
    origin: std::time::Instant,
    region: Option<[i32; 4]>,
) -> Result<
    Box<
        dyn FnMut(
            &TaskContext,
            &CaptureGrant,
            &mut Vec<u8>,
        ) -> Result<
            Option<(
                StreamDescriptor,
                crate::cc_065::CaptureGeometry,
                CapturePacket,
                X11Input,
            )>,
            Failure,
        >,
    >,
    Failure,
> {
    const INVALID: Failure = Failure::Invalid("CC-68");
    const LOST: Failure = Failure::Unavailable("CC-68");
    const CANCELLED: Failure = Failure::Cancelled("CC-68");
    use std::sync::atomic::Ordering;
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(CANCELLED);
    }
    if request.target != grant.source
        || grant.scope_id.trim().is_empty()
        || grant.expiry.is_some_and(|t| t <= SystemTime::now())
        || budget.threads == 0
        || budget.ram_bytes == 0
        || request.profile.width == 0
        || request.profile.height == 0
        || region.is_some_and(|[_, _, w, h]| w <= 0 || h <= 0)
    {
        return Err(INVALID);
    }
    #[cfg(not(target_os = "linux"))]
    {
        Err(LOST)
    }
    #[cfg(target_os = "linux")]
    {
        use rayon::prelude::*;
        use std::{fs::File, os::unix::fs::FileExt};
        use x11rb::{
            connection::Connection,
            protocol::{
                Event, composite, randr, shm, xfixes, xinput,
                xproto::{
                    ChangeWindowAttributesAux, EventMask, ImageFormat, ImageOrder, MapState,
                    VisualClass, WindowClass, change_window_attributes, free_pixmap, get_geometry,
                    get_window_attributes, query_extension, query_pointer, translate_coordinates,
                },
            },
        };

        const SHM: Failure = Failure::Unavailable("CC-68.01 · MIT-SHM 1.2 unavailable");
        const COMPOSITE: Failure = Failure::Unavailable("CC-68.01 · XComposite unavailable");
        const MONITORS: Failure = Failure::Unavailable("CC-68.03 · RandR geometry unavailable");

        // CC-67.07 / CC-68.05. Never offer XWayland as native screen capture.
        // Only a local X server is eligible for fd-based MIT-SHM.
        let display = std::env::var("DISPLAY").map_err(|_| LOST)?;
        if std::env::var_os("WAYLAND_DISPLAY").is_some()
            || std::env::var("XDG_SESSION_TYPE").is_ok_and(|v| v.eq_ignore_ascii_case("wayland"))
            || !display.strip_prefix(':').is_some_and(|s| {
                let (n, screen) = s.split_once('.').unwrap_or((s, "0"));
                !n.is_empty()
                    && n.bytes().all(|b| b.is_ascii_digit())
                    && !screen.is_empty()
                    && screen.bytes().all(|b| b.is_ascii_digit())
            })
        {
            return Err(LOST);
        }
        let (id, window) = match &grant.source {
            DeviceChoice::Display(id) => (id, false),
            DeviceChoice::Window(id) => (id, true),
            _ => return Err(INVALID),
        };
        let id: u32 = id.parse().map_err(|_| INVALID)?;
        if id == 0 {
            return Err(INVALID);
        }
        let (connection, screen) = x11rb::connect(Some(&display)).map_err(|_| LOST)?;
        if query_extension(&connection, b"XWAYLAND")
            .map_err(|_| LOST)?
            .reply()
            .map_err(|_| LOST)?
            .present
        {
            return Err(LOST);
        }
        let setup = connection.setup();
        let screen = setup.roots.get(screen).ok_or(LOST)?;
        let root = screen.root;
        let root_visual = screen.root_visual;
        if setup.image_byte_order != ImageOrder::LSB_FIRST {
            return Err(LOST);
        }
        // CC-68.01. SHM 1.2 transfers a private file descriptor; no globally
        // named SysV segment and no unbounded pixel reply on the X socket.
        let version = shm::query_version(&connection)
            .map_err(|_| SHM)?
            .reply()
            .map_err(|_| SHM)?;
        if (version.major_version, version.minor_version) < (1, 2) {
            return Err(SHM);
        }

        let pointer_enabled = request.pointer && request.pointer_metadata;
        let xfixes = pointer_enabled
            && xfixes::query_version(&connection, 5, 0)
                .ok()
                .and_then(|v| v.reply().ok())
                .is_some_and(|v| v.major_version >= 1);
        let xinput2 = pointer_enabled
            && xinput::xi_query_version(&connection, 2, 0)
                .ok()
                .and_then(|v| v.reply().ok())
                .is_some_and(|v| v.major_version >= 2);

        // CC-68.03/.05. Subscribe before taking the monitor snapshot. Cache
        // only the layout and transforms, and refresh on topology changes.
        let version = randr::query_version(&connection, 1, 5)
            .map_err(|_| MONITORS)?
            .reply()
            .map_err(|_| MONITORS)?;
        if (version.major_version, version.minor_version) < (1, 5) {
            return Err(MONITORS);
        }
        randr::select_input(
            &connection,
            root,
            randr::NotifyMask::SCREEN_CHANGE
                | randr::NotifyMask::CRTC_CHANGE
                | randr::NotifyMask::OUTPUT_CHANGE
                | randr::NotifyMask::RESOURCE_CHANGE,
        )
        .map_err(|_| MONITORS)?
        .check()
        .map_err(|_| MONITORS)?;

        // CC-68.04/.06. The native readback is the intersection with the
        // actual source. Clipping never enlarges the requested rectangle.
        let clip = move |width: u16, height: u16| -> Result<(i32, i32, u16, u16), Failure> {
            let [x, y, w, h] = region.unwrap_or([0, 0, width.into(), height.into()]);
            let right = x.saturating_add(w).min(i32::from(width));
            let bottom = y.saturating_add(h).min(i32::from(height));
            let (x, y) = (x.max(0), y.max(0));
            if right <= x || bottom <= y {
                return Err(LOST);
            }
            Ok((x, y, (right - x) as u16, (bottom - y) as u16))
        };
        let mut visual = root_visual;
        let (selected_outputs, surface_bytes) = if window {
            if id == root {
                return Err(INVALID);
            }
            let version = composite::query_version(&connection, 0, 4)
                .map_err(|_| COMPOSITE)?
                .reply()
                .map_err(|_| COMPOSITE)?;
            if (version.major_version, version.minor_version) < (0, 2) {
                return Err(COMPOSITE);
            }
            // Subscribe before naming a pixmap. Destroy/unmap terminates this
            // selection, even if another window later reuses its numeric ID.
            change_window_attributes(
                &connection,
                id,
                &ChangeWindowAttributesAux::new().event_mask(EventMask::STRUCTURE_NOTIFY),
            )
            .map_err(|_| LOST)?
            .check()
            .map_err(|_| LOST)?;
            let attrs = get_window_attributes(&connection, id)
                .map_err(|_| LOST)?
                .reply()
                .map_err(|_| LOST)?;
            let geometry = get_geometry(&connection, id)
                .map_err(|_| LOST)?
                .reply()
                .map_err(|_| LOST)?;
            if attrs.class != WindowClass::INPUT_OUTPUT
                || attrs.map_state != MapState::VIEWABLE
                || geometry.root != root
            {
                return Err(LOST);
            }
            visual = attrs.visual;

            let (_, _, w, h) = clip(geometry.width, geometry.height)?;
            let inner = u64::from(w) * u64::from(h) * 4;
            let outer = (u64::from(geometry.width) + 2 * u64::from(geometry.border_width))
                * (u64::from(geometry.height) + 2 * u64::from(geometry.border_width))
                * 4;
            let surfaces = inner
                .checked_mul(2)
                .and_then(|v| v.checked_add(outer))
                .ok_or(LOST)?;
            if surfaces > budget.ram_bytes {
                return Err(LOST);
            }
            // Automatic redirection keeps the chosen window available when
            // another window covers it. Never substitute root pixels.
            composite::redirect_window(&connection, id, composite::Redirect::AUTOMATIC)
                .map_err(|_| COMPOSITE)?
                .check()
                .map_err(|_| COMPOSITE)?;
            (None, surfaces)
        } else {
            let monitors = randr::get_monitors(&connection, root, true)
                .map_err(|_| LOST)?
                .reply()
                .map_err(|_| LOST)?;
            let monitor = monitors
                .monitors
                .iter()
                .find(|m| m.name == id && !m.outputs.is_empty())
                .ok_or(LOST)?;
            let mut outputs = monitor.outputs.clone();

            let (_, _, w, h) = clip(monitor.width, monitor.height)?;
            let surfaces = u64::from(w) * u64::from(h) * 8;
            if surfaces > budget.ram_bytes {
                return Err(LOST);
            }
            outputs.sort_unstable();
            (Some(outputs), surfaces)
        };
        // Only the standard opaque, native 24-depth, 32-bpp TrueColor
        // representation is qualified here. Reject rather than guess at
        // HDR, pseudocolor, alpha visuals or an unfamiliar channel order.
        let depth = screen.allowed_depths.iter().find(|d| {
            d.depth == 24
                && d.visuals.iter().any(|v| {
                    v.visual_id == visual
                        && v.class == VisualClass::TRUE_COLOR
                        && v.red_mask == 0x00ff0000
                        && v.green_mask == 0x0000ff00
                        && v.blue_mask == 0x000000ff
                })
        });
        if depth.is_none()
            || !setup
                .pixmap_formats
                .iter()
                .any(|f| f.depth == 24 && f.bits_per_pixel == 32 && f.scanline_pad == 32)
        {
            return Err(LOST);
        }
        // Private pool only when the scheduler admitted additional slots.
        // No global Rayon pool, no nested OpenMP teams, and no GPU transfer
        // for an already CPU-resident image. One slot needs no worker pool.
        let slots = budget
            .threads
            .min(std::thread::available_parallelism().map_or(1, |n| n.get()));
        let worker_stack = 2 * 1024 * 1024;

        // Limit the team to four parallel readers. With only one extra
        // slot, staying on this worker avoids a serial handoff.
        let workers = slots.saturating_sub(1).min(4).min(
            usize::try_from(
                (budget.ram_bytes - surface_bytes).min(budget.ram_bytes / 8) / worker_stack as u64,
            )
            .unwrap_or(usize::MAX),
        );
        let workers = if workers >= 2 { workers } else { 0 };
        let stack_bytes = (workers as u64)
            .checked_mul(worker_stack as u64)
            .ok_or(LOST)?;
        let mut pool = if workers > 0 {
            Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(workers)
                    .stack_size(worker_stack)
                    .build()
                    .map_err(|_| LOST)?,
            )
        } else {
            None
        };
        let source = grant.source.clone();
        let scope = grant.scope_id.clone();
        let expiry = grant.expiry;
        let project = ctx.project;
        let revision = ctx.revision;
        let job = ctx.job;
        let mut connection = Some(connection);
        let mut pixmap: Option<(u32, u16, u16, u16)> = None;
        let mut shared: Option<(u32, File, usize)> = None;
        let mut last_tick = None::<i64>;
        let mut needs_rebind = false;

        let mut monitors = Vec::<(randr::MonitorInfo, f32)>::new();
        let time_base = Rate {
            numerator: NonZeroU32::new(1_000_000_000).ok_or(INVALID)?,
            denominator: NonZeroU32::MIN,
        };
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        Ok(Box::new(
            move |ctx: &TaskContext, grant: &CaptureGrant, pixels: &mut Vec<u8>| {
                // Use the live operation context, never a cached grant after Stop.
                let result = (|| {
                    let check = || {
                        if ctx.cancelled.load(Ordering::Acquire)
                            || ctx.project != project
                            || ctx.revision != revision
                            || ctx.job != job
                        {
                            return Err(CANCELLED);
                        }
                        let now = SystemTime::now();
                        if grant.source != source
                            || grant.scope_id != scope
                            || expiry.is_some_and(|t| t <= now)
                            || grant.expiry.is_some_and(|t| t <= now)
                        {
                            return Err(INVALID);
                        }
                        Ok(())
                    };
                    check()?;
                    let conn = connection.as_ref().ok_or(LOST)?;

                    // CC-68.03/.05. Source identity is the initial XID or the
                    // monitor atom plus its exact physical output set. Losing
                    // the output is terminal even if it reconnects immediately.
                    let events = |binding: Option<(u32, u16, u16, u16)>| {
                        let (mut layout, mut rebind) = (false, false);
                        while let Some(event) = conn.poll_for_event().map_err(|_| LOST)? {
                            check()?;
                            match event {
                                Event::DestroyNotify(e) if window && e.window == id => {
                                    return Err(LOST);
                                }
                                Event::UnmapNotify(e) if window && e.window == id => {
                                    return Err(LOST);
                                }
                                Event::ConfigureNotify(e) if window && e.window == id => {
                                    rebind |= binding.is_none_or(|p| {
                                        (p.1, p.2, p.3) != (e.width, e.height, e.border_width)
                                    });
                                }
                                Event::ReparentNotify(e) if window && e.window == id => {
                                    rebind = true
                                }
                                Event::RandrScreenChangeNotify(_) => layout = true,
                                Event::RandrNotify(e) => {
                                    if e.sub_code == randr::Notify::OUTPUT_CHANGE {
                                        let change = e.u.as_oc();
                                        if selected_outputs
                                            .as_ref()
                                            .is_some_and(|ids| ids.contains(&change.output))
                                            && (change.connection
                                                == randr::Connection::DISCONNECTED
                                                || change.crtc == 0
                                                || change.mode == 0)
                                        {
                                            return Err(LOST);
                                        }
                                    }
                                    layout = true;
                                }
                                Event::Error(_) => return Err(LOST),
                                _ => {}
                            }
                        }
                        Ok((layout, rebind))
                    };
                    let (layout, rebind) = events(pixmap)?;
                    let rebind = std::mem::take(&mut needs_rebind) || rebind;
                    let selected = |m: &randr::MonitorInfo| {
                        selected_outputs.as_ref().is_none_or(|outputs| {
                            m.name == id
                                && m.outputs.len() == outputs.len()
                                && m.outputs.iter().all(|o| outputs.contains(o))
                        })
                    };
                    if layout || monitors.is_empty() {
                        monitors.clear();
                        let resources = randr::get_screen_resources_current(conn, root)
                            .map_err(|_| MONITORS)?
                            .reply()
                            .map_err(|_| MONITORS)?;
                        let active = randr::get_monitors(conn, root, true)
                            .map_err(|_| LOST)?
                            .reply()
                            .map_err(|_| LOST)?;
                        for m in active.monitors.into_iter().filter(selected) {
                            let mut factor = None;
                            for &output in &m.outputs {
                                check()?;
                                let info = randr::get_output_info(
                                    conn,
                                    output,
                                    resources.config_timestamp,
                                )
                                .map_err(|_| LOST)?
                                .reply()
                                .map_err(|_| LOST)?;
                                if info.status != randr::SetConfig::SUCCESS
                                    || info.connection == randr::Connection::DISCONNECTED
                                    || info.crtc == 0
                                {
                                    return Err(LOST);
                                }
                                let transform = randr::get_crtc_transform(conn, info.crtc)
                                    .map_err(|_| MONITORS)?
                                    .reply()
                                    .map_err(|_| MONITORS)?;
                                let t = transform.current_transform;
                                // A single scale cannot represent skew, perspective
                                // or a tiled display with different output scales.
                                let scale = if !transform.has_transforms {
                                    65536
                                } else if t.matrix11 > 0
                                    && t.matrix11 == t.matrix22
                                    && t.matrix33 == 65536
                                    && [
                                        t.matrix12, t.matrix13, t.matrix21, t.matrix23, t.matrix31,
                                        t.matrix32,
                                    ] == [0; 6]
                                {
                                    t.matrix11
                                } else {
                                    return Err(MONITORS);
                                };
                                if factor.replace(scale).is_some_and(|s| s != scale) {
                                    return Err(MONITORS);
                                }
                            }
                            if let Some(scale) = factor {
                                monitors.push((m, scale as f32 / 65536.0));
                            }
                        }
                        if monitors.is_empty() || !window && monitors.len() != 1 {
                            return Err(LOST);
                        }
                    }

                    // Pipeline the two geometry requests. A reparented window's
                    // client origin must be translated to the screen root.
                    let geometry =
                        get_geometry(conn, if window { id } else { root }).map_err(|_| LOST)?;
                    let position = window
                        .then(|| translate_coordinates(conn, id, root, 0, 0))
                        .transpose()
                        .map_err(|_| LOST)?;
                    // An event alone cannot guard a client-defined monitor
                    // that was removed or reassigned between reads.
                    let before = (!window)
                        .then(|| randr::get_monitors(conn, root, true))
                        .transpose()
                        .map_err(|_| LOST)?;
                    let geometry = geometry.reply().map_err(|_| LOST)?;
                    if let Some(before) = before {
                        let m = before
                            .reply()
                            .map_err(|_| LOST)?
                            .monitors
                            .into_iter()
                            .find(selected)
                            .ok_or(LOST)?;
                        let previous = &monitors[0].0;
                        if (m.x, m.y, m.width, m.height)
                            != (previous.x, previous.y, previous.width, previous.height)
                        {
                            monitors.clear();
                            return Ok(None);
                        }
                    }
                    if geometry.root != root || geometry.depth != 24 {
                        return Err(LOST);
                    }
                    let (gx, gy, sw, sh, border) = if let Some(position) = position {
                        let pos = position.reply().map_err(|_| LOST)?;
                        if !pos.same_screen {
                            return Err(LOST);
                        }
                        (
                            pos.dst_x,
                            pos.dst_y,
                            geometry.width,
                            geometry.height,
                            geometry.border_width,
                        )
                    } else {
                        let m = &monitors[0].0;
                        if m.x < 0
                            || m.y < 0
                            || i32::from(m.x) + i32::from(m.width) > i32::from(geometry.width)
                            || i32::from(m.y) + i32::from(m.height) > i32::from(geometry.height)
                        {
                            return Err(LOST);
                        }
                        (m.x, m.y, m.width, m.height, 0)
                    };
                    let (dx, dy, w, h) = clip(sw, sh)?;
                    let (ox, oy) = (i32::from(gx) + dx, i32::from(gy) + dy);
                    let x = i16::try_from(if window { i32::from(border) + dx } else { ox })
                        .map_err(|_| LOST)?;
                    let y = i16::try_from(if window { i32::from(border) + dy } else { oy })
                        .map_err(|_| LOST)?;
                    let (_, scale) = monitors
                        .iter()
                        .max_by_key(|(m, _)| {
                            let overlap = |p: i32, n: u16, q: i16, size: u16| {
                                let q = i32::from(q);
                                i64::from(
                                    ((p + i32::from(n)).min(q + i32::from(size)) - p.max(q)).max(0),
                                )
                            };
                            overlap(ox, w, m.x, m.width) * overlap(oy, h, m.y, m.height)
                        })
                        .ok_or(LOST)?;
                    let scale = *scale;
                    let stride = usize::from(w).checked_mul(4).ok_or(LOST)?;
                    let bytes = stride.checked_mul(usize::from(h)).ok_or(LOST)?;
                    let bytes_u32 = u32::try_from(bytes).map_err(|_| LOST)?;
                    // CC-45 / CC-68. Bound the private shared surface plus the
                    // returned frame. The caller must reserve any queued frames
                    // independently. Check before any server allocation or read.
                    let redirected_bytes = if window {
                        let bw = u64::from(sw) + 2 * u64::from(border);
                        let bh = u64::from(sh) + 2 * u64::from(border);
                        bw.checked_mul(bh)
                            .and_then(|n| n.checked_mul(4))
                            .ok_or(LOST)?
                    } else {
                        0
                    };
                    let needed = (bytes as u64)
                        .checked_add(pixels.capacity().max(bytes) as u64)
                        .and_then(|n| n.checked_add(redirected_bytes))
                        .and_then(|n| n.checked_add(stack_bytes))
                        .ok_or(LOST)?;
                    if needed > budget.ram_bytes {
                        return Err(LOST);
                    }
                    let drawable = if window {
                        if rebind || pixmap.is_none_or(|p| (p.1, p.2, p.3) != (sw, sh, border)) {
                            if let Some((old, ..)) = pixmap.take() {
                                free_pixmap(conn, old)
                                    .map_err(|_| LOST)?
                                    .check()
                                    .map_err(|_| LOST)?;
                            }
                            let new = conn.generate_id().map_err(|_| LOST)?;
                            composite::name_window_pixmap(conn, id, new)
                                .map_err(|_| LOST)?
                                .check()
                                .map_err(|_| LOST)?;
                            let p = get_geometry(conn, new)
                                .map_err(|_| LOST)?
                                .reply()
                                .map_err(|_| LOST)?;
                            if p.depth != 24 {
                                return Err(LOST);
                            }
                            if u32::from(p.width) != u32::from(sw) + 2 * u32::from(border)
                                || u32::from(p.height) != u32::from(sh) + 2 * u32::from(border)
                            {
                                free_pixmap(conn, new)
                                    .map_err(|_| LOST)?
                                    .check()
                                    .map_err(|_| LOST)?;
                                needs_rebind = true;
                                return Ok(None);
                            }
                            pixmap = Some((new, sw, sh, border));
                        }
                        pixmap.ok_or(LOST)?.0
                    } else {
                        root
                    };
                    if shared.as_ref().is_none_or(|s| s.2 != bytes) {
                        if let Some((old, _, _)) = shared.take() {
                            shm::detach(conn, old)
                                .map_err(|_| LOST)?
                                .check()
                                .map_err(|_| LOST)?;
                        }
                        let seg = conn.generate_id().map_err(|_| LOST)?;
                        let reply = shm::create_segment(conn, seg, bytes_u32, false)
                            .map_err(|_| LOST)?
                            .reply()
                            .map_err(|_| LOST)?;
                        let file = File::from(reply.shm_fd);
                        if file.metadata().map_err(|_| LOST)?.len() < bytes as u64 {
                            return Err(LOST);
                        }
                        shared = Some((seg, file, bytes));
                    }
                    let (seg, file, _) = shared.as_ref().ok_or(LOST)?;
                    check()?;

                    // The server executes these in order. Enqueue the trailing
                    // checks before waiting for the SHM completion fence.
                    let read = shm::get_image(
                        conn,
                        drawable,
                        x,
                        y,
                        w,
                        h,
                        u32::MAX,
                        u8::from(ImageFormat::Z_PIXMAP),
                        *seg,
                        0,
                    )
                    .map_err(|_| LOST)?;
                    let at = pointer_enabled
                        .then(|| query_pointer(conn, root))
                        .transpose()
                        .map_err(|_| LOST)?;
                    let after = window
                        .then(|| get_geometry(conn, id))
                        .transpose()
                        .map_err(|_| LOST)?;
                    let pos = window
                        .then(|| translate_coordinates(conn, id, root, 0, 0))
                        .transpose()
                        .map_err(|_| LOST)?;
                    let displays = (!window)
                        .then(|| randr::get_monitors(conn, root, true))
                        .transpose()
                        .map_err(|_| LOST)?;
                    let reply = read.reply().map_err(|_| LOST)?;
                    if reply.size != bytes_u32 || reply.depth != 24 {
                        return Err(LOST);
                    }
                    let ticks = i64::try_from(origin.elapsed().as_nanos()).map_err(|_| LOST)?;
                    if last_tick.is_some_and(|old| ticks <= old) {
                        return Err(LOST);
                    }
                    // Verify the selected monitor still has the same bounds, and
                    // discard a window sample if its geometry changed during I/O.
                    // X11 cannot promise a hardware-atomic monitor snapshot.

                    let mut discard = false;
                    if let (Some(after), Some(pos)) = (after, pos) {
                        let after = after.reply().map_err(|_| LOST)?;
                        let pos = pos.reply().map_err(|_| LOST)?;
                        if after.root != root || after.depth != 24 || !pos.same_screen {
                            return Err(LOST);
                        }
                        needs_rebind =
                            (after.width, after.height, after.border_width) != (sw, sh, border);
                        discard = (pos.dst_x, pos.dst_y) != (gx, gy);
                    }
                    if let Some(displays) = displays {
                        let m = displays
                            .reply()
                            .map_err(|_| LOST)?
                            .monitors
                            .into_iter()
                            .find(selected)
                            .ok_or(LOST)?;
                        if (m.x, m.y, m.width, m.height) != (gx, gy, sw, sh) {
                            monitors.clear();
                            discard = true;
                        }
                    }
                    // CC-68.04. Scope a requested tip to the readback, and
                    // suppress positions on unrelated or covering windows.
                    let mut pointer = None;
                    let mut sprite = None;
                    if let Some(at) = at {
                        let at = at.reply().map_err(|_| LOST)?;
                        let (px, py) = (i32::from(at.root_x) - ox, i32::from(at.root_y) - oy);
                        if at.same_screen
                            && (0..i32::from(w)).contains(&px)
                            && (0..i32::from(h)).contains(&py)
                        {
                            let mut child = at.child;
                            let mut visible = !window;
                            for _ in 0..32 {
                                if visible || child == 0 {
                                    break;
                                }
                                if child == id {
                                    visible = true;
                                    break;
                                }
                                let Some(hit) =
                                    translate_coordinates(conn, root, child, at.root_x, at.root_y)
                                        .ok()
                                        .and_then(|c| c.reply().ok())
                                else {
                                    break;
                                };
                                child = hit.child;
                            }
                            if visible {
                                pointer = Some([px as u32, py as u32]);
                                // CC-74. Keep only the sprite identity and hotspot at
                                // the already visible, in-grant tip. Never retain root coordinates.
                                if xfixes && let Ok(cookie) = xfixes::get_cursor_image(conn)
                                    && let Ok(cursor) = cookie.reply()
                                    && (cursor.x,cursor.y)==(at.root_x,at.root_y)
                                {
                                    sprite=Some((cursor.cursor_serial, [cursor.xhot.into(),cursor.yhot.into()]));
                                }
                            }
                        }
                    }
                    let (layout, changed) = events(pixmap)?;
                    if layout {
                        monitors.clear();
                    }
                    needs_rebind |= changed;
                    if discard || layout || needs_rebind {
                        return Ok(None);
                    }
                    check()?;
                    // Safe positional read of server-owned SHM. A direct mmap
                    // would require unsafe lifetime/resize invariants; retain
                    // the capture crate's forbid(unsafe_code) policy.
                    if pixels.len() < bytes {
                        pixels
                            .try_reserve_exact(bytes - pixels.len())
                            .map_err(|_| LOST)?;
                        pixels.resize(bytes, 0);
                    } else {
                        pixels.truncate(bytes);
                    }

                    // CC-68.01. Each worker reads and normalizes its own block.
                    // The next server write cannot start until every reader joins.
                    const BLOCK: usize = 256 * 1024;
                    let copy = |(i, block): (usize, &mut [u8])| {
                        check()?;
                        file.read_exact_at(block, (i * BLOCK) as u64)
                            .map_err(|_| SHM)?;
                        // Mask whole BGRx pixels so the compiler can vectorize
                        // without alignment assumptions or platform intrinsics.
                        for pixel in block.as_chunks_mut::<4>().0 {
                            *pixel = (u32::from_le_bytes(*pixel) | 0xff00_0000).to_le_bytes();
                        }
                        Ok::<_, Failure>(())
                    };
                    if let Some(pool) = pool.as_ref().filter(|_| bytes >= 1024 * 1024) {
                        pool.install(|| {
                            pixels.par_chunks_mut(BLOCK).enumerate().try_for_each(copy)
                        })?;
                    } else {
                        pixels.chunks_mut(BLOCK).enumerate().try_for_each(copy)?;
                    }
                    check()?;
                    last_tick = Some(ticks);
                    let pts = Timestamp {
                        ticks,
                        rate: time_base,
                    };
                    let size = [u32::from(w), u32::from(h)];
                    let descriptor = StreamDescriptor {
                        index: stream_index,
                        device: Some(source.clone()),
                        codec: "bgra8".into(),
                        time_base,
                        geometry: Some(Rect {
                            origin: Point {
                                x: ox as f32,
                                y: oy as f32,
                            },
                            width: f32::from(w),
                            height: f32::from(h),
                        }),
                    };
                    let geometry = crate::cc_065::CaptureGeometry {
                        native: size,
                        origin: [ox, oy],
                        scale,
                        crop: [0, 0, size[0], size[1]],
                        rotation: 0,
                    };
                    let frame = VideoFrame {
                        pts,
                        size,
                        stride,
                        format: "bgra8".into(),
                        color_space: "srgb".into(),
                        pixels: std::mem::take(pixels),
                    };
                    Ok(Some((
                        descriptor,
                        geometry,
                        CapturePacket {
                            stream: stream_index,
                            pts,
                            media: PacketData::Image(frame),
                        },
                        X11Input {
                            pointer,
                            sprite,
                            xfixes,
                            xinput2,
                        },
                    )))
                })();
                if result.is_err() {
                    // Fail closed. A lost/expired source is not re-opened under
                    // an old grant. Closing the connection frees all resources.
                    shared = None;
                    pixmap = None;
                    connection = None;
                    pool = None;
                    pixels.fill(0);
                    pixels.clear();
                }
                result
            },
        ))
    }
}
