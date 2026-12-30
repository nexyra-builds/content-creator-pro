//! CC-67 · Implement native Wayland portal and PipeWire video
//! Assignment: planning/tickets/CC-67.md
//! Prerequisites: CC-63, CC-65, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-67.03–06. The portal's one selected stream and its current negotiated
/// layout. Coordinates are native pixels. Embedded mode already paints the
/// arrow. Only metadata mode can supply a separate tip and hotspot.
pub struct WaylandFrame {
    pub descriptor: StreamDescriptor,
    pub geometry: crate::cc_065::CaptureGeometry,
    pub frame: VideoFrame,
    pub host: std::time::Instant,
    pub sequence: u64,
    pub source_sequence: Option<u64>,
    pub pointer: Option<[u32; 2]>,
    pub hotspot: Option<[i32; 2]>,
    pub cursor_mode: u32,
    pub node: u32,
    pub serial: Option<u64>,
    pub discontinuity: bool,
}

/// CC-67 · Implement native Wayland portal and PipeWire video
///
/// Replace the existing Wayland rejection with a permission-scoped display and window adapter.
///
/// GNOME and KDE users can select an authorized source, record through the portal and handle revocation.
///
/// # Implementation checklist
/// - [ ] `CC-67.01` Read source types and cursor mode capabilities.
/// - [ ] `CC-67.02` Await CreateSession, SelectSources, Start and OpenPipeWireRemote with cancellation.
/// - [ ] `CC-67.03` Use only the granted remote and returned serial or scoped node ID.
/// - [ ] `CC-67.04` Handle session closure and renegotiate size, format, buffer type and stride.
/// - [ ] `CC-67.05` Support mapped CPU buffers and qualify DMA-BUF separately.
/// - [ ] `CC-67.06` Expose post-capture crop and native region selection only when reliable.
/// - [ ] `CC-67.07` Never pass off XWayland as full native capture.
///
/// # Required behavior and failure handling
/// Record display and window on GNOME and KDE Wayland. Resize, cancel the chooser and revoke sharing. Verify selected pixels, prompt release and no unauthorized stream or silent fallback.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-67.02–06. Invoke on the capture worker with its admitted resources.
/// The request identifies a picker transaction and source kind. The portal
/// picker makes the final selection. Only a post-capture pixel crop is
/// exposed. Return Some(storage) to continue or None to release the session.
/// The consumer must hand off promptly, without holding a PipeWire buffer.
pub fn open_wayland_portal_stream(
    ctx: &TaskContext,
    request: &CaptureConfig,
    grant: &CaptureGrant,
    budget: ResourceBudget,
    stream_index: u32,
    crop: Option<[u32; 4]>,
    mut accept: impl FnMut(WaylandFrame) -> Result<Option<Vec<u8>>, Failure>,
) -> Result<StreamDescriptor, Failure> {
    const LOST: Failure = Failure::Unavailable("CC-67");
    const INVALID: Failure = Failure::Invalid("CC-67");
    const CANCELLED: Failure = Failure::Cancelled("CC-67");
    let check = || {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(CANCELLED);
        }
        if grant.expiry.is_some_and(|t| t <= SystemTime::now()) {
            return Err(LOST);
        }
        Ok(())
    };
    check()?;
    let source_type = match &request.target {
        DeviceChoice::Display(id) if !id.trim().is_empty() => 1u32,
        DeviceChoice::Window(id) if !id.trim().is_empty() => 2u32,
        _ => return Err(INVALID),
    };
    if request.target != grant.source
        || grant.scope_id.trim().is_empty()
        || budget.threads == 0
        || budget.ram_bytes == 0
        || request.profile.width == 0
        || request.profile.height == 0
        || crop.is_some_and(|[x, y, w, h]| {
            w == 0 || h == 0 || x.checked_add(w).is_none() || y.checked_add(h).is_none()
        })
    {
        return Err(INVALID);
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (source_type, stream_index, &mut accept);
        Err(LOST)
    }
    #[cfg(target_os = "linux")]
    {
        use futures_util::StreamExt;
        use pipewire::{
            self as pw, spa,
            stream::{StreamFlags, StreamState},
        };
        use spa::{
            buffer::{
                ChunkFlags, DataType,
                meta::{MetaCursor, MetaHeader, MetaHeaderFlags, Metadata},
            },
            param::{
                ParamType,
                format::{FormatProperties as Key, MediaSubtype, MediaType},
                video::{VideoFormat as Format, VideoInfoRaw},
            },
            pod::{Pod, Property, Value as PodValue, object, property},
            utils::{Fraction, Id, Rectangle, SpaTypes},
        };
        use std::{cell::Cell, collections::HashMap, rc::Rc, time::Instant};
        use zbus::{
            Proxy,
            zvariant::{OwnedFd, OwnedObjectPath, OwnedValue, Value},
        };
        type Dict = HashMap<String, OwnedValue>;
        const SERVICE: &str = "org.freedesktop.portal.Desktop";
        const BASE: &str = "/org/freedesktop/portal/desktop";
        const SCREENCAST: &str = "org.freedesktop.portal.ScreenCast";

        // CC-67.07. No X display, default PipeWire daemon or guessed node.
        let wayland = match std::env::var("XDG_SESSION_TYPE") {
            Ok(t) if !t.is_empty() => t.eq_ignore_ascii_case("wayland"),
            _ => std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty()),
        };
        if !wayland || tokio::runtime::Handle::try_current().is_ok() {
            return Err(LOST);
        }
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| LOST)?;
        runtime.block_on(async {
            // A single timer covers cancellation even while a chooser or a
            // remote call has no events. It never gates packet acquisition.
            let abort = async {
                loop {
                    if let Err(e) = check() {
                        break e;
                    }
                    tokio::time::sleep(Duration::from_millis(5)).await;
                }
            };
            tokio::pin!(abort);
            let bus = tokio::select! {
                biased;
                error = &mut abort => return Err(error),
                result = zbus::Connection::session() => result.map_err(|_| LOST)?,
            };
            let mut pending = None;
            let mut session = None;
            let run = async {
                // Activate the public portal, then pin its unique bus owner.
                // The private bus connection gives each request a fresh path.
                let service = Proxy::new(&bus, SERVICE, BASE, SCREENCAST)
                    .await
                    .map_err(|_| LOST)?;
                service
                    .get_property::<u32>("version")
                    .await
                    .map_err(|_| LOST)?;
                let mut ownership = service.receive_owner_changed().await.map_err(|_| LOST)?;
                let owner = zbus::fdo::DBusProxy::new(&bus)
                    .await
                    .map_err(|_| LOST)?
                    .get_name_owner(SERVICE.try_into().map_err(|_| LOST)?)
                    .await
                    .map_err(|_| LOST)?;
                let portal = Proxy::new(&bus, owner.clone(), BASE, SCREENCAST)
                    .await
                    .map_err(|_| LOST)?;
                let mut disconnected = portal.receive_owner_changed().await.map_err(|_| LOST)?;
                let types = portal
                    .get_property::<u32>("AvailableSourceTypes")
                    .await
                    .map_err(|_| LOST)?;
                let cursors = portal
                    .get_property::<u32>("AvailableCursorModes")
                    .await
                    .map_err(|_| LOST)?;
                if types & source_type == 0 {
                    return Err(LOST);
                }
                let cursor_mode = match request.pointer {
                    true if request.pointer_metadata && cursors & 4 != 0 => 4u32,
                    true if cursors & 2 == 0 && cursors & 4 != 0 => 4u32,
                    true if cursors & 2 != 0 => 2,
                    false if cursors & 1 != 0 => 1,
                    _ => return Err(LOST),
                };
                let sender = bus
                    .unique_name()
                    .ok_or(LOST)?
                    .as_str()
                    .trim_start_matches(':')
                    .replace('.', "_");
                let token = "nexyra_session";
                let path = OwnedObjectPath::try_from(format!("{BASE}/session/{sender}/{token}"))
                    .map_err(|_| LOST)?;
                let handle = session.insert(
                    Proxy::new(
                        &bus,
                        owner.clone(),
                        path.clone(),
                        "org.freedesktop.portal.Session",
                    )
                    .await
                    .map_err(|_| LOST)?,
                );
                let mut closed = handle.receive_signal("Closed").await.map_err(|_| LOST)?;
                let capture = async {
                    let mut selection = None;
                    for (method, id) in [
                        ("CreateSession", "create"),
                        ("SelectSources", "select"),
                        ("Start", "start"),
                    ] {
                        check()?;
                        let reply_path =
                            OwnedObjectPath::try_from(format!("{BASE}/request/{sender}/{id}"))
                                .map_err(|_| LOST)?;
                        let req = pending.insert(
                            Proxy::new(
                                &bus,
                                owner.clone(),
                                reply_path.clone(),
                                "org.freedesktop.portal.Request",
                            )
                            .await
                            .map_err(|_| LOST)?,
                        );
                        // Subscribe first, including to immediate denials.
                        let mut replies = req.receive_signal("Response").await.map_err(|_| LOST)?;
                        let mut opts = HashMap::from([("handle_token", Value::from(id))]);
                        let received: OwnedObjectPath = match method {
                            "CreateSession" => {
                                opts.insert("session_handle_token", Value::from(token));
                                portal.call(method, &(opts,)).await
                            }
                            "SelectSources" => {
                                opts.insert("types", Value::from(source_type));
                                opts.insert("multiple", Value::from(false));
                                opts.insert("cursor_mode", Value::from(cursor_mode));
                                portal.call(method, &(&path, opts)).await
                            }
                            _ => portal.call(method, &(&path, "", opts)).await,
                        }
                        .map_err(|_| LOST)?;
                        if received != reply_path {
                            return Err(LOST);
                        }
                        let msg = replies.next().await.ok_or(LOST)?;
                        let (code, mut values) =
                            msg.body().deserialize::<(u32, Dict)>().map_err(|_| LOST)?;
                        pending = None;
                        match code {
                            0 => (),
                            1 => return Err(CANCELLED),
                            _ => return Err(LOST),
                        }
                        match method {
                            "CreateSession" => {
                                let returned = values.remove("session_handle").ok_or(LOST)?;
                                if <&str>::try_from(&returned).ok() != Some(path.as_str())
                                    && OwnedObjectPath::try_from(returned).ok().as_ref()
                                        != Some(&path)
                                {
                                    return Err(LOST);
                                }
                            }
                            "Start" => {
                                let mut streams = Vec::<(u32, Dict)>::try_from(
                                    values.remove("streams").ok_or(LOST)?,
                                )
                                .map_err(|_| LOST)?;
                                if streams.len() != 1 {
                                    return Err(LOST);
                                }
                                selection = streams.pop();
                            }
                            _ => (),
                        }
                    }
                    let (node, mut info) = selection.ok_or(LOST)?;
                    if matches!(node, 0 | u32::MAX)
                        || info
                            .remove("source_type")
                            .map(u32::try_from)
                            .transpose()
                            .map_err(|_| LOST)?
                            .is_some_and(|v| v != source_type)
                    {
                        return Err(LOST);
                    }
                    let serial = info
                        .remove("pipewire-serial")
                        .map(u64::try_from)
                        .transpose()
                        .map_err(|_| LOST)?;
                    if matches!(serial, Some(0 | u64::MAX)) {
                        return Err(LOST);
                    }
                    let (left, top) = info
                        .remove("position")
                        .map(<(i32, i32)>::try_from)
                        .transpose()
                        .map_err(|_| LOST)?
                        .unwrap_or_default();
                    let logical = info
                        .remove("size")
                        .map(<(i32, i32)>::try_from)
                        .transpose()
                        .map_err(|_| LOST)?;
                    if logical.is_some_and(|(w, h)| w <= 0 || h <= 0) {
                        return Err(LOST);
                    }
                    check()?;
                    let remote: OwnedFd = portal
                        .call("OpenPipeWireRemote", &(&path, Dict::new()))
                        .await
                        .map_err(|_| LOST)?;
                    check()?;

                    // CC-67.03. This remote has the authority of this one
                    // picker only. Never reconnect to a recycled node ID.
                    pw::init();
                    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(|_| LOST)?;
                    let context = pw::context::ContextRc::new(&mainloop, None).map_err(|_| LOST)?;
                    let core = context
                        .connect_fd_rc(remote.into(), None)
                        .map_err(|_| LOST)?;
                    let mut props = pw::properties::properties! {
                        "media.type" => "Video", "media.category" => "Capture", "media.role" => "Screen",
                        "node.dont-fallback" => "true", "node.dont-move" => "true",
                        "node.follow-default-target" => "false"
                    };
                    if let Some(id) = serial {
                        props.insert("target.object", id.to_string());
                    }
                    let stream = pw::stream::StreamBox::new(&core, "Nexyra screen", props)
                        .map_err(|_| LOST)?;
                    let lost = Rc::new(Cell::new(false));
                    let fault = lost.clone();
                    let _core_events = core
                        .add_listener_local()
                        .error(move |_, _, _, _| fault.set(true))
                        .register();
                    let fault = lost.clone();
                    let stopped = lost.clone();
                    let current = Rc::new(Cell::new(None));
                    let negotiated = current.clone();

                    // CC-67.04–05. Request linear mapped memory and metadata
                    // on every format negotiation. Do not advertise DMA-BUF.
                    let serialize = |object| {
                        spa::pod::serialize::PodSerializer::serialize(
                            std::io::Cursor::new(Vec::new()),
                            &PodValue::Object(object),
                        )
                        .map(|(cursor, _)| cursor.into_inner())
                        .map_err(|_| LOST)
                    };
                    let metadata = |kind, size| {
                        serialize(object!(
                            SpaTypes::ObjectParamMeta,
                            ParamType::Meta,
                            Property::new(spa::sys::SPA_PARAM_META_type, PodValue::Id(Id(kind))),
                            Property::new(spa::sys::SPA_PARAM_META_size, PodValue::Int(size))
                        ))
                    };
                    let mut params = vec![
                        serialize(object!(
                            SpaTypes::ObjectParamBuffers,
                            ParamType::Buffers,
                            Property::new(
                                spa::sys::SPA_PARAM_BUFFERS_dataType,
                                PodValue::Int(
                                    (1 << DataType::MemFd.as_raw())
                                        | (1 << DataType::MemPtr.as_raw())
                                )
                            )
                        ))?,
                        metadata(MetaHeader::META_TYPE, size_of::<MetaHeader>() as i32)?,
                    ];
                    if cursor_mode == 4 {
                        params.push(metadata(
                            MetaCursor::META_TYPE,
                            (size_of::<MetaCursor>()
                                + size_of::<spa::sys::spa_meta_bitmap>()
                                + 256 * 256 * 4) as i32,
                        )?);
                    }
                    let ready = Rc::new(Cell::new(false));
                    let notice = ready.clone();
                    let _events = stream
                        .add_local_listener::<()>()
                        .state_changed(move |_, _, _, new| {
                            if matches!(new, StreamState::Error(_) | StreamState::Unconnected) {
                                stopped.set(true);
                            }
                        })
                        .param_changed(move |stream, _, id, pod| {
                            if id != ParamType::Format.as_raw() {
                                return;
                            }
                            negotiated.set(None);
                            let Some(pod) = pod else { return };
                            let mut format = VideoInfoRaw::new();
                            if !matches!(
                                spa::param::format_utils::parse_format(pod),
                                Ok((MediaType::Video, MediaSubtype::Raw))
                            ) || format.parse(pod).is_err()
                                || !matches!(
                                    format.format(),
                                    Format::BGRA | Format::RGBA | Format::BGRx | Format::RGBx
                                )
                            {
                                fault.set(true);
                                return;
                            }
                            let Rectangle { width, height } = format.size();
                            let bytes = u64::from(width) * u64::from(height);
                            if bytes == 0
                                || bytes > budget.ram_bytes / 8
                                || bytes > u64::from(u32::MAX) / 4
                            {
                                fault.set(true);
                                return;
                            }
                            let mut pods: Vec<_> =
                                params.iter().filter_map(|v| Pod::from_bytes(v)).collect();
                            if pods.len() != params.len()
                                || stream.update_params(&mut pods).is_err()
                            {
                                fault.set(true);
                                return;
                            }
                            negotiated.set(Some(format));
                        })
                        .process(move |_, _| notice.set(true))
                        .register()
                        .map_err(|_| LOST)?;
                    let profile = &request.profile;
                    let fps = Fraction {
                        num: profile.fps.numerator.get(),
                        denom: profile.fps.denominator.get(),
                    };
                    let max_side = (budget.ram_bytes / 8).min(i32::MAX as u64) as u32;
                    if u64::from(profile.width) * u64::from(profile.height) > budget.ram_bytes / 8
                        || profile.width > max_side
                        || profile.height > max_side
                    {
                        return Err(LOST);
                    }
                    let offer = serialize(object!(
                        SpaTypes::ObjectParamFormat,
                        ParamType::EnumFormat,
                        property!(Key::MediaType, Id, MediaType::Video),
                        property!(Key::MediaSubtype, Id, MediaSubtype::Raw),
                        property!(
                            Key::VideoFormat,
                            Choice,
                            Enum,
                            Id,
                            Format::BGRA,
                            Format::BGRA,
                            Format::BGRx,
                            Format::RGBA,
                            Format::RGBx
                        ),
                        property!(
                            Key::VideoSize,
                            Choice,
                            Range,
                            Rectangle,
                            Rectangle {
                                width: profile.width,
                                height: profile.height
                            },
                            Rectangle {
                                width: 1,
                                height: 1
                            },
                            Rectangle {
                                width: max_side,
                                height: max_side
                            }
                        ),
                        property!(
                            Key::VideoFramerate,
                            Choice,
                            Range,
                            Fraction,
                            fps,
                            Fraction { num: 0, denom: 1 },
                            // Portal sources may run at the monitor refresh rate.
                            Fraction { num: 240, denom: 1 }
                        )
                    ))?;
                    stream
                        .connect(
                            spa::utils::Direction::Input,
                            serial.is_none().then_some(node),
                            StreamFlags::AUTOCONNECT
                                | StreamFlags::MAP_BUFFERS
                                | StreamFlags::DONT_RECONNECT,
                            &mut [Pod::from_bytes(&offer).ok_or(LOST)?],
                        )
                        .map_err(|_| LOST)?;
                    let rate = Rate {
                        numerator: NonZeroU32::new(1_000_000_000).ok_or(INVALID)?,
                        denominator: NonZeroU32::MIN,
                    };
                    let epoch = Instant::now();
                    let mut pixels = Vec::<u8>::new();
                    let mut sequence = 0u64;
                    let mut previous = None;
                    let mut gap = false;
                    let mut scale = None;
                    loop {
                        // PipeWire wakes immediately for media. Bound the idle
                        // wait on this private worker so a suspended stream
                        // still services portal revocation and cancellation.
                        tokio::task::yield_now().await;
                        check()?;
                        // A process notification can represent several queued
                        // buffers. Drain them without waiting for a new edge.
                        let wait = if ready.get() { pw::loop_::Timeout::None } else {
                            pw::loop_::Timeout::Finite(Duration::from_millis(4))
                        };
                        if mainloop.loop_().iterate(wait) < 0 || lost.get() {
                            return Err(LOST);
                        }
                        if !ready.replace(false) {
                            continue;
                        }
                        let Some(mut buffer) = stream.dequeue_buffer() else {
                            continue;
                        };
                        ready.set(true);
                        let host = Instant::now();
                        let Some(format) = current.get() else {
                            gap = true;
                            continue;
                        };
                        let Rectangle { width, height } = format.size();
                        let header = buffer.find_meta::<MetaHeader>();
                        let flags = header.map_or(MetaHeaderFlags::empty(), |h| h.flags());
                        if flags.intersects(MetaHeaderFlags::CORRUPTED | MetaHeaderFlags::GAP) {
                            gap = true;
                            continue;
                        }
                        let source_sequence = header.map(|h| h.seq());
                        let pts = header.map(|h| h.pts()).filter(|&t| t != i64::MIN);
                        let ticks = match pts {
                            Some(v) => v,
                            None => i64::try_from(host.duration_since(epoch).as_nanos())
                                .map_err(|_| LOST)?,
                        };
                        let discontinuity = gap
                            || flags.contains(MetaHeaderFlags::DISCONT)
                            || previous.is_some_and(
                                |(old, has_clock, last): (i64, bool, Option<u64>)| {
                                    old >= ticks
                                        || has_clock != pts.is_some()
                                        || last
                                            .zip(source_sequence)
                                            .is_some_and(|(a, b)| a.wrapping_add(1) != b)
                                },
                            );
                        let pointer_data = buffer
                            .find_meta::<MetaCursor>()
                            .filter(|m| cursor_mode == 4 && m.is_valid())
                            .and_then(|m| {
                                let p = m.position();
                                let h = m.hotspot();
                                let x = u32::try_from(p.x).ok()?;
                                let y = u32::try_from(p.y).ok()?;
                                let hotspot = (m.bitmap_offset() as usize
                                    >= size_of::<MetaCursor>())
                                .then_some([h.x, h.y]);
                                (x < width && y < height).then_some(([x, y], hotspot))
                            });
                        let [plane] = buffer.datas_mut() else {
                            return Err(LOST);
                        };
                        if !matches!(plane.type_(), DataType::MemFd | DataType::MemPtr)
                            || !plane.flags().contains(spa::buffer::DataFlags::READABLE)
                            || plane.as_raw().chunk.is_null()
                        {
                            return Err(LOST);
                        }
                        let chunk = plane.chunk();
                        let len = chunk.size() as usize;
                        if len == 0
                            || chunk.flags().contains(ChunkFlags::CORRUPTED)
                            || chunk.as_raw().flags & spa::sys::SPA_CHUNK_FLAG_EMPTY as i32 != 0
                        {
                            gap = true;
                            continue;
                        }
                        let offset = chunk.offset() as usize;
                        let pitch = chunk.stride();
                        let row = pitch.unsigned_abs() as usize;
                        let stride = width as usize * 4;
                        let bytes = stride.checked_mul(height as usize).ok_or(LOST)?;
                        let span = row
                            .checked_mul(height as usize - 1)
                            .and_then(|v| v.checked_add(stride))
                            .ok_or(LOST)?;
                        let data = plane.data().filter(|d| !d.is_empty()).ok_or(LOST)?;
                        let offset = offset % data.len();
                        if row < stride
                            || span > len
                            || offset.checked_add(len).is_none_or(|end| end > data.len())
                            || data.len() as u64 > budget.ram_bytes - bytes as u64
                        {
                            return Err(LOST);
                        }
                        let region = crop.unwrap_or([0, 0, width, height]);
                        let [x, y, w, h] = region;
                        if x + w > width || y + h > height {
                            return Err(INVALID);
                        }
                        // The portal reports initial compositor units. A
                        // subsequent window resize is not a new DPI estimate.
                        let scale = *scale.get_or_insert_with(|| {
                            logical.map_or(1.0, |(w, _)| width as f32 / w as f32)
                        });
                        let src = &data[offset..offset + span];
                        // Release a previously larger frame if the negotiated
                        // plane plus the old allocation would exceed the lease.
                        if pixels.capacity() as u64 > budget.ram_bytes - data.len() as u64 {
                            pixels = Vec::new();
                        }
                        pixels.clear();
                        pixels.try_reserve_exact(bytes).map_err(|_| LOST)?;
                        if pitch > 0 && row == stride {
                            pixels.extend_from_slice(src);
                        } else {
                            for i in 0..height as usize {
                                let row_index = if pitch < 0 {
                                    height as usize - 1 - i
                                } else {
                                    i
                                };
                                let begin = row_index * row;
                                pixels.extend_from_slice(&src[begin..begin + stride]);
                            }
                        }
                        drop(buffer);
                        if matches!(format.format(), Format::BGRx | Format::RGBx) {
                            // Force opaque padding in packed words, as in CC-68.
                            for pixel in pixels.as_chunks_mut::<4>().0 {
                                *pixel = (u32::from_le_bytes(*pixel) | 0xff00_0000).to_le_bytes();
                            }
                        }
                        let codec = if matches!(format.format(), Format::BGRA | Format::BGRx) {
                            "bgra8"
                        } else {
                            "rgba8"
                        };
                        let descriptor = StreamDescriptor {
                            index: stream_index,
                            device: Some(request.target.clone()),
                            codec: codec.into(),
                            time_base: rate,
                            geometry: Some(Rect {
                                origin: Point {
                                    x: left as f32,
                                    y: top as f32,
                                },
                                width: width as f32,
                                height: height as f32,
                            }),
                        };
                        let geometry = crate::cc_065::CaptureGeometry {
                            native: [width, height],
                            origin: [left, top],
                            scale,
                            crop: region,
                            rotation: 0,
                        };
                        let frame = VideoFrame {
                            pts: Timestamp { ticks, rate },
                            size: geometry.native,
                            stride,
                            format: codec.into(),
                            color_space: "srgb".into(),
                            pixels,
                        };
                        // Yield the worker reactor before publishing, so a
                        // queued Closed or owner loss wins over another frame.
                        tokio::task::yield_now().await;
                        check()?;
                        let output = WaylandFrame {
                            descriptor: descriptor.clone(),
                            geometry,
                            frame,
                            host,
                            sequence,
                            source_sequence,
                            pointer: pointer_data.map(|v| v.0),
                            hotspot: pointer_data.and_then(|v| v.1),
                            cursor_mode,
                            node,
                            serial,
                            discontinuity,
                        };
                        let storage = accept(output)?;
                        check()?;
                        let Some(storage) = storage else {
                            return Ok(descriptor);
                        };
                        pixels = storage;
                        previous = Some((ticks, pts.is_some(), source_sequence));
                        gap = false;
                        sequence = sequence.checked_add(1).ok_or(LOST)?;
                    }
                };
                tokio::select! {
                    biased;
                    _ = closed.next()=>Err(LOST),
                    _ = disconnected.next()=>Err(LOST),
                    _ = ownership.next()=>Err(LOST),
                    result = capture => result,
                }
            };
            let result = tokio::select! {
                biased;
                error = &mut abort => Err(error),
                result = run => result,
            };
            // Drop the stream before releasing the grant. On interruption
            // the pending request may still own a system picker.
            let _ = tokio::time::timeout(Duration::from_millis(250), async {
                if let Some(p) = pending {
                    let _ = p.call_noreply("Close", &()).await;
                }
                if let Some(s) = session {
                    let _ = s.call_noreply("Close", &()).await;
                }
                let _ = bus.close().await;
            })
            .await;
            result
        })
    }
}
