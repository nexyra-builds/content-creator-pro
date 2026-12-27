//! CC-69 · Capture Linux microphone, monitor audio and optional camera independently
//! Assignment: planning/tickets/CC-69.md
//! Prerequisites: CC-64, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-69 · Capture Linux microphone, monitor audio and optional camera independently
///
/// Build separate device routes for X11 and Wayland with actual data validation.
///
/// Voice and computer output can be muted independently, while camera capture remains opt-in.
///
/// # Implementation checklist
/// - [ ] `CC-69.01` Enumerate authorized microphone, camera and output routes.
/// - [ ] `CC-69.02` Open a PipeWire mic stream and distinct monitor for the selected sink.
/// - [ ] `CC-69.03` Qualify a PulseAudio-compatible route where needed on X11.
/// - [ ] `CC-69.04` Acquire a camera stream only when explicitly enabled and permissions allow.
/// - [ ] `CC-69.05` Preserve stream IDs, clock units and reconnect gaps across route changes.
/// - [ ] `CC-69.06` Release media nodes on Stop or cancellation.
///
/// # Required behavior and failure handling
/// Play a tone into the selected sink while speaking, mute the two tracks separately and unplug the webcam. Check the surviving screen stream, distinct audio and zero camera opens in off mode.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// CC-69.01–06. Worker-only. Device names are exact registry node names or,
/// for an explicitly selected PulseAudio X11 session, source and sink names.
/// No default devices, arbitrary monitor names or automatic backend switches.
/// Camera captures use PipeWire in either session. Reserve the three IDs at
/// first_stream for mic, output and camera in that order, even when disabled.
/// Each enabled route needs one worker. A fresh call after an interruption
/// revalidates the grant, keeps its ID and starts a new clock segment.
///
/// The sink may swap the owned payload with a spare for a bounded writer.
/// Return false to stop all requested inputs. An interruption arrives with
/// its own host time and no packet. Returning true there keeps other inputs
/// alive. The result still reports the loss, never a successful empty probe.
pub fn open_linux_av_sources(
    ctx: &TaskContext,
    devices: &[DeviceChoice],
    grants: &[CaptureGrant],
    first_stream: u32,
    budget: ResourceBudget,
    pulse_x11: bool,
    stall_timeout: Duration,
    accept: impl Fn(LinuxInput<'_>) -> Result<bool, Failure> + Sync,
) -> Result<Vec<StreamDescriptor>, Failure> {
    use std::sync::atomic::Ordering;
    const INVALID: Failure = Failure::Invalid("CC-69");
    const LOST: Failure = Failure::Unavailable("CC-69");
    const CANCEL: Failure = Failure::Cancelled("CC-69");
    if ctx.cancelled.load(Ordering::Acquire) {
        return Err(CANCEL);
    }
    if devices.is_empty() {
        return Ok(Vec::new());
    }
    if devices.len() > 3 || stall_timeout.is_zero() || first_stream.checked_add(2).is_none() {
        return Err(INVALID);
    }
    if budget.threads < devices.len() || budget.ram_bytes < devices.len() as u64 * 8 {
        return Err(LOST);
    }
    let mut routes = Vec::with_capacity(devices.len());
    let mut seen = [false; 3];
    for device in devices {
        let (role, name) = match device {
            DeviceChoice::Microphone(name) => (0, name),
            DeviceChoice::SystemAudio(name) => (1, name),
            DeviceChoice::Camera(name) => (2, name),
            _ => return Err(INVALID),
        };
        let mut matches = grants.iter().filter(|g| &g.source == device);
        let grant = matches.next().ok_or(INVALID)?;
        if std::mem::replace(&mut seen[role], true)
            || name.trim().is_empty()
            || name.contains('\0')
            || matches.next().is_some()
            || grant.scope_id.trim().is_empty()
        {
            return Err(INVALID);
        }
        if grant.expiry.is_some_and(|t| t <= SystemTime::now()) {
            return Err(LOST);
        }
        routes.push((first_stream + role as u32, name.as_str(), grant, role));
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (accept, pulse_x11);
        Err(LOST)
    }
    #[cfg(target_os = "linux")]
    {
        use libpulse_binding as pa;
        use pipewire::{
            self as pw, spa,
            stream::{StreamFlags, StreamState},
        };
        use spa::{
            buffer::{
                ChunkFlags, DataType,
                meta::{MetaHeader, MetaHeaderFlags, Metadata},
            },
            param::{
                ParamType,
                audio::{AudioFormat, AudioInfoRaw},
                format::{FormatProperties as Key, MediaSubtype, MediaType},
                video::{VideoFormat as Format, VideoInfoRaw},
            },
            pod::{Pod, Property, Value, object, property},
            utils::{Fraction, Id, Rectangle, SpaTypes},
        };
        use std::{
            cell::{Cell, RefCell},
            rc::Rc,
            time::Instant,
        };
        if pulse_x11
            && (seen[0] || seen[1])
            && std::env::var_os("XDG_SESSION_TYPE").as_deref() != Some(std::ffi::OsStr::new("x11"))
        {
            return Err(INVALID);
        }
        let stop = std::sync::atomic::AtomicBool::new(false);
        let epoch = Instant::now();
        let limit = usize::try_from(budget.ram_bytes / devices.len() as u64).unwrap_or(usize::MAX);
        let capture = |(index, name, grant, role): (u32, &str, &CaptureGrant, usize)| {
            let camera = role == 2;
            let monitor = role == 1;
            let pulse = pulse_x11 && !camera;
            let rate = Rate {
                numerator: NonZeroU32::new(if pulse { 48000 } else { 1_000_000_000 })
                    .ok_or(INVALID)?,
                denominator: NonZeroU32::MIN,
            };
            let mut desc = StreamDescriptor {
                index,
                device: Some(grant.source.clone()),
                time_base: rate,
                codec: if camera { "bgra8" } else { "f32le" }.into(),
                geometry: None,
            };
            let last = Cell::new(epoch);
            let delivered = Cell::new(false);
            let running = || {
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(CANCEL);
                }
                if stop.load(Ordering::Acquire) {
                    return Ok(false);
                }
                if grant.expiry.is_some_and(|t| t <= SystemTime::now())
                    || last.get().elapsed() >= stall_timeout
                {
                    return Err(LOST);
                }
                Ok(true)
            };
            let mut packet = if camera {
                PacketData::Image(VideoFrame {
                    pts: Timestamp { ticks: 0, rate },
                    size: [0; 2],
                    stride: 0,
                    format: "bgra8".into(),
                    color_space: "srgb".into(),
                    pixels: Vec::new(),
                })
            } else {
                PacketData::Sound(AudioBuffer {
                    pts: Timestamp { ticks: 0, rate },
                    sample_rate: NonZeroU32::new(48000).ok_or(INVALID)?,
                    channels: 2,
                    samples: Vec::new(),
                })
            };
            // Never retain a server buffer while invoking a writer. Only
            // validated, nonempty samples are eligible for preflight.
            let publish = |descriptor: &StreamDescriptor, media: &mut PacketData, host, gap| {
                if running()? {
                    let keep = accept(LinuxInput::Data {
                        descriptor,
                        media,
                        host,
                        discontinuity: gap || !delivered.get(),
                    })
                    .inspect_err(|_| stop.store(true, Ordering::Release))?;
                    delivered.set(true);
                    last.set(host);
                    if !keep {
                        stop.store(true, Ordering::Release);
                    }
                }
                Ok::<_, Failure>(())
            };
            let decode = |packet: &mut PacketData, data: &[u8], ticks| {
                let PacketData::Sound(audio) = packet else {
                    return Err(INVALID);
                };
                if data.is_empty() || data.len() > limit || !data.len().is_multiple_of(8) {
                    return Err(LOST);
                }
                audio.pts = Timestamp { ticks, rate };
                audio.channels = 2;
                audio.sample_rate = NonZeroU32::new(48000).ok_or(INVALID)?;
                audio.samples.clear();
                audio
                    .samples
                    .try_reserve_exact(data.len() / 4)
                    .map_err(|_| LOST)?;
                if cfg!(target_endian = "little")
                    && let Ok(floats) = bytemuck::try_cast_slice::<_, f32>(data)
                {
                    audio.samples.extend_from_slice(floats);
                } else {
                    audio.samples.extend(
                        data.as_chunks::<4>()
                            .0
                            .iter()
                            .map(|b| f32::from_le_bytes(*b)),
                    );
                }
                if !audio.samples.iter().all(|s| s.is_finite()) {
                    return Err(LOST);
                }
                Ok(())
            };
            let result = (|| -> Result<(), Failure> {
                if !running()? {
                    return Ok(());
                }
                if pulse {
                    // CC-69.01, .03. Resolve a sink's actual monitor and
                    // cross-check its parent. Never infer it from a suffix.
                    use pa::{
                        callbacks::ListResult,
                        context,
                        mainloop::standard::Mainloop,
                        operation,
                        stream::{self, PeekResult},
                        time::MicroSeconds,
                    };
                    let mut ml = Mainloop::new().ok_or(LOST)?;
                    let mut server = context::Context::new(&ml, "Nexyra capture").ok_or(LOST)?;
                    server
                        .connect(None, context::FlagSet::NOAUTOSPAWN, None)
                        .map_err(|_| LOST)?;
                    let mut drive = |drain: bool| {
                        // The binding passes this integer unscaled to
                        // pa_mainloop_prepare, whose native unit is ms.
                        ml.prepare(Some(MicroSeconds(if drain { 0 } else { 4 })))
                            .map_err(|_| LOST)?;
                        ml.poll().map_err(|_| LOST)?;
                        ml.dispatch().map_err(|_| LOST)?;
                        Ok::<_, Failure>(())
                    };
                    while running()? && server.get_state() != context::State::Ready {
                        if matches!(
                            server.get_state(),
                            context::State::Failed | context::State::Terminated
                        ) {
                            return Err(LOST);
                        }
                        drive(false)?;
                    }
                    if !running()? {
                        return Ok(());
                    }
                    let target = Rc::new(RefCell::new(None));
                    if monitor {
                        let chosen = name.to_owned();
                        let found = target.clone();
                        let mut op = server.introspect().get_sink_info_list(move |entry| {
                            if matches!(entry, ListResult::Error) {
                                found.take();
                                return;
                            }
                            if let ListResult::Item(info) = entry
                                && info.name.as_deref() == Some(chosen.as_str())
                            {
                                *found.borrow_mut() = Some((info.index, info.monitor_source));
                            }
                        });
                        while op.get_state() == operation::State::Running {
                            match running().and_then(|run| {
                                if run {
                                    drive(false).map(|_| true)
                                } else {
                                    Ok(false)
                                }
                            }) {
                                Ok(true) => {}
                                other => {
                                    op.cancel();
                                    other?;
                                    return Ok(());
                                }
                            }
                        }
                        if !running()? {
                            return Ok(());
                        }
                        if op.get_state() != operation::State::Done || target.borrow().is_none() {
                            return Err(LOST);
                        }
                    }
                    let found = Rc::new(RefCell::new(None));
                    let output = found.clone();
                    let chosen = name.to_owned();
                    let sink = *target.borrow();
                    let mut op = server.introspect().get_source_info_list(move |entry| {
                        if matches!(entry, ListResult::Error) {
                            output.take();
                            return;
                        }
                        if let ListResult::Item(info) = entry
                            && let Some(id) = info.name.as_deref()
                        {
                            let authorized = match sink {
                                Some((parent, child)) => {
                                    info.index == child
                                        && info.monitor_of_sink == Some(parent)
                                        && info
                                            .monitor_of_sink_name
                                            .as_deref()
                                            .is_none_or(|id| id == chosen)
                                }
                                None => info.monitor_of_sink.is_none() && id == chosen,
                            };
                            if authorized {
                                *output.borrow_mut() = Some((info.index, id.to_owned()));
                            }
                        }
                    });
                    while op.get_state() == operation::State::Running {
                        match running().and_then(|run| {
                            if run {
                                drive(false).map(|_| true)
                            } else {
                                Ok(false)
                            }
                        }) {
                            Ok(true) => {}
                            other => {
                                op.cancel();
                                other?;
                                return Ok(());
                            }
                        }
                    }
                    if !running()? {
                        return Ok(());
                    }
                    if op.get_state() != operation::State::Done {
                        return Err(LOST);
                    }
                    let (node, source) = found.borrow_mut().take().ok_or(LOST)?;
                    let spec = pa::sample::Spec {
                        format: pa::sample::Format::F32le,
                        channels: 2,
                        rate: 48000,
                    };
                    let mut input = stream::Stream::new(&mut server, "Nexyra input", &spec, None)
                        .ok_or(LOST)?;
                    let overflow = Rc::new(Cell::new(false));
                    let flag = overflow.clone();
                    input.set_overflow_callback(Some(Box::new(move || flag.set(true))));
                    let attr = pa::def::BufferAttr {
                        maxlength: u32::try_from(limit.min(48000 * 8)).map_err(|_| LOST)?,
                        tlength: u32::MAX,
                        prebuf: u32::MAX,
                        minreq: u32::MAX,
                        fragsize: 1920,
                    };
                    if !running()? {
                        return Ok(());
                    }
                    input
                        .connect_record(
                            Some(&source),
                            Some(&attr),
                            stream::FlagSet::DONT_MOVE | stream::FlagSet::ADJUST_LATENCY,
                        )
                        .map_err(|_| LOST)?;
                    let mut ticks = 0i64;
                    let mut gap = false;
                    let mut drain = false;
                    while running()? {
                        drive(drain)?;
                        drain = false;
                        match input.get_state() {
                            stream::State::Ready => {}
                            stream::State::Creating => continue,
                            _ => return Err(LOST),
                        }
                        if input.get_device_index() != Some(node)
                            || input.get_device_name().as_deref() != Some(&source)
                        {
                            return Err(LOST);
                        }
                        if input.readable_size().ok_or(LOST)? == 0 {
                            continue;
                        }
                        let host = Instant::now();
                        let (len, hole) = match input.peek().map_err(|_| LOST)? {
                            PeekResult::Empty => continue,
                            PeekResult::Hole(n) => (n, true),
                            PeekResult::Data(bytes) => {
                                decode(&mut packet, bytes, ticks)?;
                                (bytes.len(), false)
                            }
                        };
                        input.discard().map_err(|_| LOST)?;
                        if len == 0 || !len.is_multiple_of(8) {
                            return Err(LOST);
                        }
                        ticks = ticks
                            .checked_add(i64::try_from(len / 8).map_err(|_| LOST)?)
                            .ok_or(LOST)?;
                        drain = true;
                        if hole {
                            gap = true;
                            continue;
                        }
                        publish(&desc, &mut packet, host, overflow.replace(false) || gap)?;
                        gap = false;
                    }
                    return Ok(());
                }
                // CC-69.01–02, .04. Match both the authorized node name
                // and its media class in a complete registry round trip.
                // Bind the serial so that a recycled numeric ID cannot grant
                // access to a different device. Removal ends only this route.
                pw::init();
                let ml = pw::main_loop::MainLoopRc::new(None).map_err(|_| LOST)?;
                let context = pw::context::ContextRc::new(&ml, None).map_err(|_| LOST)?;
                let core = context.connect_rc(None).map_err(|_| LOST)?;
                let registry = core.get_registry().map_err(|_| LOST)?;
                let target = Rc::new(Cell::new(None));
                let lost = Rc::new(Cell::new(false));
                let chosen = name.to_owned();
                let class = ["Audio/Source", "Audio/Sink", "Video/Source"][role];
                let device = target.clone();
                let removed = target.clone();
                let duplicate = lost.clone();
                let gone = lost.clone();
                // Routing preferences alone are insufficient. Check the
                // actual graph before releasing any captured samples. Only
                // inspect links again on graph changes, never rescan per frame.
                let links = Rc::new(RefCell::new(std::collections::HashMap::new()));
                let dirty = Rc::new(Cell::new(true));
                let add_links = links.clone();
                let drop_links = links.clone();
                let added = dirty.clone();
                let deleted = dirty.clone();
                let _registry = registry
                    .add_listener_local()
                    .global(move |obj| {
                        if obj.type_ == pw::types::ObjectType::Link {
                            if let Some(props) = obj.props.as_ref()
                                && let Some(input) = props
                                    .get("link.input.node")
                                    .and_then(|s| s.parse::<u32>().ok())
                            {
                                let from = props
                                    .get("link.output.node")
                                    .and_then(|s| s.parse::<u32>().ok());
                                add_links.borrow_mut().insert(obj.id, (input, from));
                                added.set(true);
                            }
                            return;
                        }
                        if obj.type_ != pw::types::ObjectType::Node {
                            return;
                        }
                        if let Some(props) = obj.props.as_ref()
                            && props.get("node.name") == Some(&chosen)
                            && props.get("media.class") == Some(class)
                        {
                            let serial = props
                                .get("object.serial")
                                .and_then(|s| s.parse::<u64>().ok());
                            if device.replace(serial.map(|s| (obj.id, s))).is_some()
                                || serial.is_none()
                            {
                                duplicate.set(true);
                            }
                        }
                    })
                    .global_remove(move |id| {
                        if drop_links.borrow_mut().remove(&id).is_some() {
                            deleted.set(true);
                        }
                        if removed.get().is_some_and(|(node, _)| node == id) {
                            gone.set(true);
                        }
                    })
                    .register();
                let done = Rc::new(Cell::new(false));
                let ready = done.clone();
                let error = lost.clone();
                let pending = core.sync(0).map_err(|_| LOST)?;
                let _server = core
                    .add_listener_local()
                    .done(move |id, seq| {
                        if id == pw::core::PW_ID_CORE && seq == pending {
                            ready.set(true);
                        }
                    })
                    .error(move |_, _, _, _| error.set(true))
                    .register();
                let drive = |drain| {
                    let wait = if drain {
                        pw::loop_::Timeout::None
                    } else {
                        pw::loop_::Timeout::Finite(Duration::from_millis(4))
                    };
                    if ml.loop_().iterate(wait) < 0 || lost.get() {
                        Err(LOST)
                    } else {
                        Ok(())
                    }
                };
                while running()? && !done.get() {
                    drive(false)?;
                }
                if !running()? {
                    return Ok(());
                }
                let (node, serial) = target.get().ok_or(LOST)?;
                let mut props = pw::properties::properties! {
                    "media.category"=>"Capture",
                    "node.dont-fallback"=>"true","node.dont-move"=>"true",
                    "node.follow-default-target"=>"false"
                };
                props.insert("target.object", serial.to_string());
                props.insert("media.type", if camera { "Video" } else { "Audio" });
                props.insert("media.role", if camera { "Camera" } else { "Production" });
                if !camera {
                    // Request short audio blocks without forcing a global
                    // quantum or assuming that the device accepted it.
                    props.insert("node.latency", "256/48000");
                }
                if monitor {
                    props.insert("stream.capture.sink", "true");
                }
                let stream = pw::stream::StreamBox::new(
                    &core,
                    ["Nexyra microphone", "Nexyra output", "Nexyra camera"][role],
                    props,
                )
                .map_err(|_| LOST)?;
                let encode = |obj| {
                    spa::pod::serialize::PodSerializer::serialize(
                        std::io::Cursor::new(Vec::new()),
                        &Value::Object(obj),
                    )
                    .map(|(c, _)| c.into_inner())
                    .map_err(|_| LOST)
                };
                let offers = if camera {
                    // Prefer a useful webcam mode at presentation frame rates.
                    // Some V4L2 sources choose the smallest matching resolution.
                    let mut offers = Vec::new();
                    for (width, height, rate) in
                        [(1280, 720, 24), (640, 360, 24), (640, 360, 0), (1, 1, 0)]
                    {
                        let min = Rectangle { width, height };
                        let max = Rectangle {
                            width: i32::MAX as u32,
                            height: i32::MAX as u32,
                        };
                        offers.push(encode(object!(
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
                                Format::RGBx,
                                Format::RGB,
                                Format::BGR,
                                Format::YUY2,
                                Format::UYVY
                            ),
                            property!(
                                Key::VideoSize,
                                Choice,
                                Range,
                                Rectangle,
                                Rectangle {
                                    width: 1280,
                                    height: 720
                                },
                                min,
                                max
                            ),
                            property!(
                                Key::VideoFramerate,
                                Choice,
                                Range,
                                Fraction,
                                Fraction { num: 30, denom: 1 },
                                Fraction {
                                    num: rate,
                                    denom: 1
                                },
                                Fraction {
                                    num: i32::MAX as u32,
                                    denom: 1
                                }
                            )
                        ))?);
                    }
                    offers
                } else {
                    let mut info = AudioInfoRaw::new();
                    info.set_format(AudioFormat::F32LE);
                    info.set_rate(48000);
                    info.set_channels(2);
                    let mut positions = [0; spa::sys::SPA_AUDIO_MAX_CHANNELS as usize];
                    positions[..2].copy_from_slice(&[
                        spa::sys::SPA_AUDIO_CHANNEL_FL,
                        spa::sys::SPA_AUDIO_CHANNEL_FR,
                    ]);
                    info.set_position(positions);
                    vec![encode(spa::pod::Object {
                        type_: SpaTypes::ObjectParamFormat.as_raw(),
                        id: ParamType::EnumFormat.as_raw(),
                        properties: info.into(),
                    })?]
                };
                let header = encode(object!(
                    SpaTypes::ObjectParamMeta,
                    ParamType::Meta,
                    Property::new(
                        spa::sys::SPA_PARAM_META_type,
                        Value::Id(Id(MetaHeader::META_TYPE))
                    ),
                    Property::new(
                        spa::sys::SPA_PARAM_META_size,
                        Value::Int(size_of::<MetaHeader>() as i32)
                    )
                ))?;
                let buffers = encode(object!(
                    SpaTypes::ObjectParamBuffers,
                    ParamType::Buffers,
                    Property::new(
                        spa::sys::SPA_PARAM_BUFFERS_dataType,
                        Value::Int(
                            (1 << DataType::MemFd.as_raw()) | (1 << DataType::MemPtr.as_raw())
                        )
                    )
                ))?;
                let format = Rc::new(Cell::new(None));
                let open = format.clone();
                let ready = Rc::new(Cell::new(false));
                let notice = ready.clone();
                let errors = lost.clone();
                let disconnected = lost.clone();
                let renegotiated = Rc::new(Cell::new(true));
                let changed = renegotiated.clone();
                let _listener = stream
                    .add_local_listener::<()>()
                    .state_changed(move |_, _, _, s| {
                        if matches!(s, StreamState::Error(_) | StreamState::Unconnected) {
                            disconnected.set(true);
                        }
                    })
                    .param_changed(move |stream, _, id, pod| {
                        if id != ParamType::Format.as_raw() {
                            return;
                        }
                        changed.set(true);
                        open.set(None);
                        let Some(pod) = pod else {
                            return;
                        };
                        let mut image = VideoInfoRaw::new();
                        let mut audio = AudioInfoRaw::new();
                        let valid = match spa::param::format_utils::parse_format(pod) {
                            Ok((MediaType::Video, MediaSubtype::Raw)) if camera => {
                                image.parse(pod).is_ok()
                                    && matches!(
                                        image.format(),
                                        Format::BGRA
                                            | Format::BGRx
                                            | Format::RGBA
                                            | Format::RGBx
                                            | Format::RGB
                                            | Format::BGR
                                            | Format::YUY2
                                            | Format::UYVY
                                    )
                                    && image.size().width != 0
                                    && image.size().height != 0
                                    && u64::from(image.size().width)
                                        * u64::from(image.size().height)
                                        <= limit as u64 / 4
                            }
                            Ok((MediaType::Audio, MediaSubtype::Raw)) if !camera => {
                                audio.parse(pod).is_ok()
                                    && audio.format() == AudioFormat::F32LE
                                    && audio.rate() == 48000
                                    && audio.channels() == 2
                            }
                            _ => false,
                        };
                        let (Some(meta), Some(mem)) =
                            (Pod::from_bytes(&header), Pod::from_bytes(&buffers))
                        else {
                            errors.set(true);
                            return;
                        };
                        if !valid || stream.update_params(&mut [meta, mem]).is_err() {
                            errors.set(true);
                            return;
                        }
                        open.set(Some(image));
                    })
                    .process(move |_, _| notice.set(true))
                    .register()
                    .map_err(|_| LOST)?;
                if !running()? {
                    return Ok(());
                }
                stream
                    .connect(
                        spa::utils::Direction::Input,
                        None,
                        StreamFlags::AUTOCONNECT
                            | StreamFlags::DONT_RECONNECT
                            | StreamFlags::MAP_BUFFERS,
                        &mut offers
                            .iter()
                            .map(|bytes| Pod::from_bytes(bytes).ok_or(LOST))
                            .collect::<Result<Vec<_>, _>>()?,
                    )
                    .map_err(|_| LOST)?;
                let mut linked = false;
                let mut prior = None;
                let mut gap = false;
                while running()? {
                    drive(ready.get())?;
                    if dirty.replace(false) {
                        let mut found = false;
                        for &(input, source) in links.borrow().values() {
                            if input == stream.node_id() {
                                if source != Some(node) {
                                    return Err(LOST);
                                }
                                found = true;
                            }
                        }
                        if linked && !found {
                            return Err(LOST);
                        }
                        linked = found;
                    }
                    if !ready.replace(false) {
                        continue;
                    }
                    let Some(mut buffer) = stream.dequeue_buffer() else {
                        continue;
                    };
                    ready.set(true);
                    if !linked {
                        dirty.set(true);
                        gap = true;
                        continue;
                    }
                    let host = Instant::now();
                    let Some(image) = format.get() else {
                        gap = true;
                        continue;
                    };
                    let header = buffer.find_meta::<MetaHeader>();
                    let flags = header.map_or(MetaHeaderFlags::empty(), |h| h.flags());
                    if flags.contains(MetaHeaderFlags::CORRUPTED)
                        || (camera && flags.contains(MetaHeaderFlags::GAP))
                    {
                        gap = true;
                        continue;
                    }
                    let native = header.map(|h| h.pts()).filter(|&t| t != i64::MIN);
                    let ticks = native.unwrap_or(
                        i64::try_from(host.duration_since(epoch).as_nanos()).map_err(|_| LOST)?,
                    );
                    let seq = header.map(|h| h.seq());
                    // SPA audio sequences count samples, while video counts
                    // pictures. A timestamp reset starts a new CC-66 segment.
                    gap |= renegotiated.replace(false)
                        || flags.contains(MetaHeaderFlags::DISCONT)
                        || prior.is_some_and(|(prev, clock, next): (i64, bool, Option<u64>)| {
                            prev >= ticks
                                || clock != native.is_some()
                                || (seq.is_some() && next != seq)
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
                    let empty = flags.contains(MetaHeaderFlags::GAP)
                        || chunk.as_raw().flags & spa::sys::SPA_CHUNK_FLAG_EMPTY as i32 != 0;
                    if len == 0
                        || chunk.flags().contains(ChunkFlags::CORRUPTED)
                        || (camera && empty)
                    {
                        gap = true;
                        continue;
                    }
                    let offset = chunk.offset() as usize;
                    let stride = chunk.stride();
                    let data = plane.data().filter(|p| !p.is_empty()).ok_or(LOST)?;
                    let start = offset % data.len();
                    let src = data
                        .get(start..start.checked_add(len).ok_or(LOST)?)
                        .ok_or(LOST)?;
                    if camera {
                        let PacketData::Image(frame) = &mut packet else {
                            return Err(INVALID);
                        };
                        let Rectangle { width, height } = image.size();
                        let row = (width as usize).checked_mul(4).ok_or(LOST)?;
                        let packed = matches!(image.format(), Format::RGB | Format::BGR);
                        let yuv = matches!(image.format(), Format::YUY2 | Format::UYVY);
                        if yuv && width % 2 != 0 {
                            return Err(LOST);
                        }
                        let incoming = if yuv {
                            width as usize * 2
                        } else if packed {
                            width as usize * 3
                        } else {
                            row
                        };
                        let pitch = if stride == 0 {
                            incoming
                        } else {
                            stride.unsigned_abs() as usize
                        };
                        // Packed camera samples share chroma across each pair of pixels.
                        // Untagged V4L2 frames default to limited-range BT.601.
                        let full = image.color_range() == spa::sys::SPA_VIDEO_COLOR_RANGE_0_255;
                        let hd = image.color_matrix() == spa::sys::SPA_VIDEO_COLOR_MATRIX_BT709;
                        let (bias, scale, bu, gu, gv, rv) = match (full, hd) {
                            (false, false) => (16, 298, 516, 100, 208, 409),
                            (false, true) => (16, 298, 541, 55, 136, 459),
                            (true, false) => (0, 256, 454, 88, 183, 359),
                            (true, true) => (0, 256, 475, 48, 120, 403),
                        };
                        let rows = height as usize;
                        let size = row.checked_mul(rows).ok_or(LOST)?;
                        if size > limit
                            || pitch < incoming
                            || pitch
                                .checked_mul(rows - 1)
                                .and_then(|n| n.checked_add(incoming))
                                .is_none_or(|n| n > len)
                        {
                            return Err(LOST);
                        }
                        frame.pixels.clear();
                        frame.pixels.try_reserve_exact(size).map_err(|_| LOST)?;
                        for y in 0..rows {
                            let origin = if stride < 0 { rows - 1 - y } else { y };
                            let line = &src[origin * pitch..origin * pitch + incoming];
                            if yuv {
                                for &[a, b, c, d] in line.as_chunks::<4>().0 {
                                    let (y0, u, y1, v) = if image.format() == Format::YUY2 {
                                        (a, b, c, d)
                                    } else {
                                        (b, a, d, c)
                                    };
                                    let u = i32::from(u) - 128;
                                    let v = i32::from(v) - 128;
                                    for luma in [y0, y1] {
                                        let y = (i32::from(luma) - bias) * scale + 128;
                                        let byte = |value: i32| (value >> 8).clamp(0, 255) as u8;
                                        frame.pixels.extend_from_slice(&[
                                            byte(y + rv * v),
                                            byte(y - gu * u - gv * v),
                                            byte(y + bu * u),
                                            255,
                                        ]);
                                    }
                                }
                            } else if packed {
                                for &[r, g, b] in line.as_chunks::<3>().0 {
                                    frame.pixels.extend_from_slice(&[r, g, b, 255]);
                                }
                            } else {
                                frame.pixels.extend_from_slice(line);
                            }
                        }
                        if matches!(image.format(), Format::BGRx | Format::RGBx) {
                            for pixel in frame.pixels.chunks_exact_mut(4) {
                                pixel[3] = 255;
                            }
                        }
                        let codec = if matches!(
                            image.format(),
                            Format::BGRA | Format::BGRx | Format::BGR
                        ) {
                            "bgra8"
                        } else {
                            "rgba8"
                        };
                        if desc.codec != codec {
                            codec.clone_into(&mut desc.codec);
                        }
                        if frame.format != codec {
                            codec.clone_into(&mut frame.format);
                        }
                        if frame.color_space != "srgb" {
                            "srgb".clone_into(&mut frame.color_space);
                        }
                        desc.geometry = Some(Rect {
                            origin: Point { x: 0., y: 0. },
                            width: width as f32,
                            height: height as f32,
                        });
                        frame.size = [width, height];
                        frame.stride = row;
                        frame.pts = Timestamp { ticks, rate };
                    } else {
                        if !matches!(stride, 0 | 8) {
                            return Err(LOST);
                        }
                        if empty {
                            // A delivered, sized silent buffer advances the audio clock.
                            // Its memory may still contain samples from the previous turn.
                            if !len.is_multiple_of(8) || len > limit {
                                return Err(LOST);
                            }
                            let PacketData::Sound(audio) = &mut packet else {
                                return Err(INVALID);
                            };
                            audio.pts = Timestamp { ticks, rate };
                            audio.samples.clear();
                            audio.samples.resize(len / 4, 0.);
                        } else {
                            decode(&mut packet, src, ticks)?;
                        }
                    }
                    drop(buffer);
                    prior = Some((
                        ticks,
                        native.is_some(),
                        seq.map(|s| s.wrapping_add(if camera { 1 } else { len as u64 / 8 })),
                    ));
                    publish(&desc, &mut packet, host, gap)?;
                    gap = false;
                }
                Ok(())
            })();
            // All native listeners, buffers and handles are out of scope
            // before a loss notification can trigger a fresh permission flow.
            if let Err(error) = result {
                if error == LOST
                    && !stop.load(Ordering::Acquire)
                    && !ctx.cancelled.load(Ordering::Acquire)
                {
                    if !accept(LinuxInput::Interrupted {
                        stream: index,
                        device: &grant.source,
                        host: Instant::now(),
                    })
                    .inspect_err(|_| stop.store(true, Ordering::Release))?
                    {
                        stop.store(true, Ordering::Release);
                    }
                } else {
                    stop.store(true, Ordering::Release);
                }
                return Err(error);
            }
            delivered.get().then_some(desc).ok_or(LOST)
        };
        std::thread::scope(|scope| {
            let mut workers = Vec::with_capacity(routes.len());
            let mut streams = Vec::with_capacity(routes.len());
            for route in routes {
                let capture = &capture;
                let signal = &stop;
                match std::thread::Builder::new()
                    .name(format!("cc69-{}", route.0))
                    .spawn_scoped(scope, move || {
                        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            capture(route)
                        }));
                        result.unwrap_or_else(|_| {
                            signal.store(true, Ordering::Release);
                            Err(LOST)
                        })
                    }) {
                    Ok(worker) => workers.push(worker),
                    Err(_) => {
                        stop.store(true, Ordering::Release);
                        return Err(LOST);
                    }
                }
            }
            let mut failure = None;
            for worker in workers {
                match worker.join().map_err(|_| LOST)? {
                    Ok(stream) => streams.push(stream),
                    Err(error) if failure.is_none() || error != LOST => failure = Some(error),
                    _ => {}
                }
            }
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(CANCEL);
            }
            failure.map_or(Ok(streams), Err)
        })
    }
}

/// CC-69.05. Host time pairs with the packet's unrounded source clock.
/// Interrupted carries no fabricated silence or replacement picture.
pub enum LinuxInput<'a> {
    Data {
        descriptor: &'a StreamDescriptor,
        media: &'a mut PacketData,
        host: std::time::Instant,
        discontinuity: bool,
    },
    Interrupted {
        stream: u32,
        device: &'a DeviceChoice,
        host: std::time::Instant,
    },
}
