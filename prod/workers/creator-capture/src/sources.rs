//! CC-64, CC-67–73. List identities without opening any recording stream.
//! Live acquisition uses only the user's selected entries.
use super::*;
use creator_contracts::Failure;
use creator_ipc::capture::Sources;

pub fn enumerate(_ffmpeg: &Path, flags: &str) -> Result<Sources> {
    let mut list = Sources::default();
    list.speakers.push((String::new(), "System default".into()));
    if flags.is_empty() {
        return Ok(list);
    }
    // CC-12. Jammy uses CPAL's default ALSA output. Keep the same device
    // identities as the playback host, independent of portal capture.
    #[cfg(not(all(target_os = "linux", feature = "pipewire-output")))]
    {
        use cpal::traits::{DeviceTrait, HostTrait};
        if let Ok(outputs) = cpal::default_host().output_devices() {
            for d in outputs {
                if let (Ok(id), Ok(desc)) = (d.id(), d.description()) {
                    list.speakers.push((id.to_string(), desc.name().to_owned()));
                }
            }
        }
    }
    let screen = flags.contains('s');
    let mic = flags.contains('m');
    let camera = flags.contains('c');
    let sound = flags.contains('o');
    if !screen && !mic && !camera && !sound {
        return Ok(list);
    }
    #[cfg(target_os = "linux")]
    {
        if screen {
            if std::env::var_os("WAYLAND_DISPLAY").is_some()
                || std::env::var("XDG_SESSION_TYPE")
                    .is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
            {
                list.screens.push((
                    "display:portal".into(),
                    "Display · choose in system picker".into(),
                ));
                list.screens.push((
                    "window:portal".into(),
                    "Window · choose in system picker".into(),
                ));
            } else {
                use x11rb::{
                    connection::Connection,
                    protocol::{
                        randr,
                        xproto::{self, AtomEnum, MapState},
                    },
                };
                let error = "Cannot list X11 displays.";
                let (conn, index) = x11rb::connect(None).map_err(|_| error)?;
                let root = conn.setup().roots[index].root;
                let screens = randr::get_monitors(&conn, root, true)
                    .map_err(|_| error)?
                    .reply()
                    .map_err(|_| error)?;
                for m in screens.monitors.iter().filter(|m| !m.outputs.is_empty()) {
                    let label = xproto::get_atom_name(&conn, m.name)
                        .ok()
                        .and_then(|c| c.reply().ok())
                        .map(|r| String::from_utf8_lossy(&r.name).into_owned())
                        .unwrap_or_else(|| m.name.to_string());
                    list.screens.push((
                        format!("display:{}", m.name),
                        format!("{label} · {} × {}", m.width, m.height),
                    ));
                }
                let atom = |name: &[u8]| {
                    xproto::intern_atom(&conn, true, name)
                        .ok()?
                        .reply()
                        .ok()
                        .map(|r| r.atom)
                        .filter(|&id| id != 0)
                };
                let windows = atom(b"_NET_CLIENT_LIST")
                    .and_then(|id| {
                        xproto::get_property(&conn, false, root, id, AtomEnum::WINDOW, 0, 256)
                            .ok()?
                            .reply()
                            .ok()
                    })
                    .and_then(|p| p.value32().map(|v| v.collect::<Vec<_>>()))
                    .or_else(|| {
                        xproto::query_tree(&conn, root)
                            .ok()?
                            .reply()
                            .ok()
                            .map(|q| q.children)
                    })
                    .unwrap_or_default();
                let title = atom(b"_NET_WM_NAME");
                for id in windows.into_iter().take(256) {
                    if !xproto::get_window_attributes(&conn, id)
                        .ok()
                        .and_then(|r| r.reply().ok())
                        .is_some_and(|a| a.map_state == MapState::VIEWABLE && !a.override_redirect)
                    {
                        continue;
                    }
                    for key in [title, Some(AtomEnum::WM_NAME.into())]
                        .into_iter()
                        .flatten()
                    {
                        if let Some(name) =
                            xproto::get_property(&conn, false, id, key, AtomEnum::ANY, 0, 64)
                                .ok()
                                .and_then(|c| c.reply().ok())
                                .map(|p| String::from_utf8_lossy(&p.value).trim().to_owned())
                                .filter(|s| !s.is_empty())
                        {
                            if name == "Content Creator Pro by Nexyra" {
                                break;
                            }
                            list.screens
                                .push((format!("window:{id}"), format!("Window · {name}")));
                            break;
                        }
                    }
                }
            }
        }
        // Read the session registry only. CC-69 verifies class, node name,
        // serial and live links again inside the acquisition thread.
        {
            let out = Command::new(creator_probe::tool("pw-dump")?)
                .stdin(Stdio::null())
                .output()
                .map_err(|_| "Cannot list PipeWire devices.")?;
            let nodes = out
                .status
                .success()
                .then(|| serde_json::from_slice::<Vec<serde_json::Value>>(&out.stdout).ok())
                .flatten()
                .ok_or("Cannot read PipeWire device list.")?;
            // The analog jack often changes only the active card route.
            // Match its profile device rather than guessing from the card name.
            for node in &nodes {
                if node["type"] != "PipeWire:Interface:Node" {
                    continue;
                }
                let p = &node["info"]["props"];
                let Some(id) = p["node.name"].as_str() else {
                    continue;
                };
                let name = p["node.description"].as_str().unwrap_or(id);
                let route = p["device.id"].as_u64().and_then(|card| {
                    let profile = p["card.profile.device"].as_u64()?;
                    let device = nodes.iter().find(|n| n["id"] == card)?;
                    device["info"]["params"]["Route"]
                        .as_array()?
                        .iter()
                        .find(|r| r["device"] == profile)?["description"]
                        .as_str()
                });
                let label = route.map_or_else(|| name.to_owned(), |r| format!("{r} · {name}"));
                #[cfg(feature = "pipewire-output")]
                if p["media.class"] == "Audio/Sink" {
                    // CPAL also enumerates running application streams. Only
                    // address actual playback sinks in the device chooser.
                    let key = cpal::DeviceId::new(cpal::HostId::PipeWire, id);
                    list.speakers.push((key.to_string(), label.clone()));
                }
                let devices = match p["media.class"].as_str() {
                    Some("Video/Source") if camera => &mut list.cameras,
                    Some("Audio/Source") if mic => &mut list.microphones,
                    Some("Audio/Sink") if sound => &mut list.outputs,
                    _ => continue,
                };
                devices.push((id.into(), label));
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        use screencapturekit::prelude::*;
        if screen {
            let content = SCShareableContent::create()
                .with_on_screen_windows_only(true)
                .get()
                .map_err(|_| "Allow Screen Recording in macOS Privacy & Security and retry.")?;
            for d in content.displays() {
                list.screens.push((
                    format!("display:{}", d.display_id()),
                    format!(
                        "Display {} · {} × {}",
                        d.display_id(),
                        d.width(),
                        d.height()
                    ),
                ));
            }
            for w in content.windows() {
                if let (Some(app), Some(title)) = (w.owning_application(), w.title())
                    && !title.is_empty()
                {
                    list.screens.push((
                        format!("window:{}:{}", w.window_id(), app.process_id()),
                        format!("Window · {title}"),
                    ));
                }
            }
        }
        if sound {
            list.outputs.push(("system".into(), "Mac audio".into()));
        }
        if mic || camera {
            let result = Command::new(_ffmpeg)
                .args([
                    "-hide_banner",
                    "-f",
                    "avfoundation",
                    "-list_devices",
                    "true",
                    "-i",
                    "",
                ])
                .stdin(Stdio::null())
                .output()
                .map_err(|_| "Cannot list AVFoundation devices.")?;
            let mut audio = false;
            let description = String::from_utf8_lossy(&result.stderr);
            for line in description.lines() {
                if line.contains("AVFoundation audio devices:") {
                    audio = true;
                    continue;
                }
                if !(if audio { mic } else { camera }) {
                    continue;
                }
                if let Some((id, name)) =
                    line.split_once("] [").and_then(|(_, s)| s.split_once("] "))
                    && id.parse::<usize>().is_ok()
                    && !name.starts_with("Capture screen")
                {
                    // AVFoundation renumbers the list on plug/unplug.
                    // FFmpeg also accepts unique, unambiguous name prefixes.
                    let named = !name.is_empty()
                        && !name.contains(':')
                        && !name.starts_with("none")
                        && !name.starts_with("default")
                        && name
                            .trim_start()
                            .chars()
                            .next()
                            .is_some_and(char::is_alphabetic)
                        && description
                            .lines()
                            .filter_map(|line| line.split_once("] [")?.1.split_once("] "))
                            .filter(|(_, other)| other.starts_with(name))
                            .count()
                            == 1;
                    let key = if named {
                        format!("avname:{name}")
                    } else {
                        id.to_owned()
                    };
                    if audio {
                        list.microphones.push((key, name.into()));
                    } else {
                        list.cameras.push((key, name.into()));
                    }
                }
            }
        }
    }
    #[cfg(windows)]
    {
        if screen {
            // SAFETY: this short-lived enumeration command owns the calling
            // thread. Balance every successful WinRT initialization.
            #[allow(unsafe_code)]
            let supported = unsafe {
                use windows::Win32::System::WinRT::*;
                if RoInitialize(RO_INIT_MULTITHREADED).is_ok() {
                    let available =
                        windows::Graphics::Capture::GraphicsCaptureSession::IsSupported()
                            .unwrap_or(false);
                    RoUninitialize();
                    available
                } else {
                    false
                }
            };
            if supported {
                list.screens.push((
                    "window:portal".into(),
                    "Window or display · choose in system picker".into(),
                ));
            }
            list.screens.push((
                "display:desktop".into(),
                "Entire desktop · all displays".into(),
            ));
        }
        if sound {
            list.outputs = list.speakers[1..].to_vec();
        }
        // Prefer stable WASAPI endpoint IDs, including USB and jack endpoints
        // with duplicate display names. DirectShow resamples other formats.
        let mut fallback = false;
        if mic {
            use cpal::traits::{DeviceTrait, HostTrait};
            if let Ok(devices) = cpal::default_host().input_devices() {
                for d in devices {
                    if let (Ok(id), Ok(desc), Ok(cfg)) =
                        (d.id(), d.description(), d.default_input_config())
                        && matches!(cfg.sample_format(), cpal::SampleFormat::U8 | cpal::SampleFormat::I16
                            | cpal::SampleFormat::I24 | cpal::SampleFormat::I32 | cpal::SampleFormat::I64
                            | cpal::SampleFormat::F32 | cpal::SampleFormat::F64)
                        && matches!(cfg.sample_rate(), 44100 | 48000)
                        && cfg.channels() > 0
                    {
                        list.microphones
                            .push((format!("endpoint:{id}"), desc.name().to_owned()));
                    } else {
                        fallback = true;
                    }
                }
            }
        }
        if camera || (mic && (fallback || list.microphones.is_empty())) {
            use std::os::windows::process::CommandExt;
            let result = Command::new(_ffmpeg)
                .creation_flags(0x08000000)
                .args([
                    "-hide_banner",
                    "-list_devices",
                    "true",
                    "-f",
                    "dshow",
                    "-i",
                    "dummy",
                ])
                .stdin(Stdio::null())
                .output()
                .map_err(|_| "Cannot list Windows capture devices.")?;
            for line in String::from_utf8_lossy(&result.stderr).lines() {
                if let Some(name) = line.split('"').nth(1) {
                    if camera && line.ends_with("(video)") {
                        list.cameras.push((name.into(), name.into()));
                    }
                    if mic
                        && line.ends_with("(audio)")
                        && !list.microphones.iter().any(|(_, n)| n == name)
                    {
                        list.microphones.push((name.into(), name.into()));
                    }
                }
            }
        }
    }
    if screen && list.screens.is_empty() {
        return Err("No usable display or window. Check screen permissions and retry.".into());
    }
    Ok(list)
}

// CC-63/64. Latest-picture slots bound memory even during slow encoding.
// Lossless audio is separately bounded. Overflow interrupts the take.
pub struct Feed {
    #[cfg(any(windows, target_os = "macos"))]
    pub inputs: Mutex<Vec<Process>>,
    pub ctx: TaskContext,
    pub frames: [Mutex<Option<(StreamDescriptor, VideoFrame, Instant, Option<PointerSample>)>>; 2],
    pub audio: mpsc::SyncSender<(StreamDescriptor, AudioBuffer, Instant)>,
    pub failures: mpsc::SyncSender<(u32, String)>,
}

impl Feed {
    fn picture(&self, mut desc: StreamDescriptor, mut frame: VideoFrame, host: Instant, mut pointer: Option<PointerSample>) -> Vec<u8> {
        let index = usize::from(desc.index != 0);
        if frame.format == "rgba8" {
            for px in frame.pixels.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
            frame.format = "bgra8".into();
        }
        desc.codec.clone_from(&frame.format);
        // Reduce a UHD screen once on its capture thread. Both the clean
        // encoder and PiP compositor can then consume the same HD pixels.
        // Average 2x2 blocks in place, reading each source row before reuse.
        let [w, h] = frame.size;
        if index == 0
            && w >= 3840
            && h >= 2160
            && w % 2 == 0
            && h % 2 == 0
            && frame.stride == w as usize * 4
        {
            let pitch = frame.stride;
            for y in 0..(h as usize / 2) {
                for x in 0..(w as usize / 2) {
                    let a = 2 * y * pitch + x * 8;
                    let out = (y * pitch / 2) + x * 4;
                    for c in 0..4 {
                        let i = a + c;
                        let p = &frame.pixels;
                        let sum = u16::from(p[i])
                            + u16::from(p[i + 4])
                            + u16::from(p[i + pitch])
                            + u16::from(p[i + pitch + 4]);
                        frame.pixels[out + c] = ((sum + 2) >> 2) as u8;
                    }
                }
            }
            frame.stride = pitch / 2;
            frame.size = [w / 2, h / 2];
            if let Some(tip)=pointer.as_mut() {
                tip.tip.x*=0.5;
                tip.tip.y*=0.5;
                tip.scale*=0.5;
            }
            frame.pixels.truncate(frame.stride * (h as usize / 2));
            if let Some(rect) = &mut desc.geometry {
                rect.width = (w / 2) as f32;
                rect.height = (h / 2) as f32;
            }
        }
        self.frames[index]
            .lock()
            .unwrap()
            .replace((desc, frame, host, pointer))
            .map(|(_, frame, _, _)| frame.pixels)
            .unwrap_or_default()
    }

    fn sound(
        &self,
        desc: StreamDescriptor,
        sound: AudioBuffer,
        host: Instant,
    ) -> std::result::Result<(), Failure> {
        self.audio
            .try_send((desc, sound, host))
            .map_err(|_| Failure::Unavailable("Audio queue full"))
    }
}

pub fn start(
    feed: Arc<Feed>,
    request: Arc<CaptureConfig>,
    budget: ResourceBudget,
    _ffmpeg: &Path,
    _editor_pid: u32,
    _owner: Option<u32>,
    screen_enabled: bool,
) {
    #[cfg(target_os = "linux")]
    let start = Instant::now();
    let grant = |source: DeviceChoice| CaptureGrant {
        source,
        scope_id: "explicit-record-selection".into(),
        expiry: None,
    };
    #[cfg(windows)]
    #[allow(unsafe_code)]
    if screen_enabled && matches!(&request.target, DeviceChoice::Window(id) if id == "portal") {
        let screen = feed.clone();
        let config = request.clone();
        std::thread::spawn(move || {
            use creator_capture_api::cc_070::{WindowsDisplay, open_windows_graphics_capture};
            use windows::{
                Graphics::DirectX::Direct3D11::IDirect3DDevice,
                Win32::{
                    Foundation::HMODULE,
                    Graphics::{
                        Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP},
                        Direct3D11::*, Dxgi::IDXGIDevice,
                    },
                    System::{
                        Performance::{QueryPerformanceCounter, QueryPerformanceFrequency},
                        WinRT::{Direct3D11::CreateDirect3D11DeviceFromDXGIDevice, *},
                    },
                    UI::WindowsAndMessaging::*,
                },
                core::{Interface, w},
            };
            const DEVICE: Failure =
                Failure::Unavailable("Windows capture device unavailable. Try Entire desktop.");
            const PICKER: Failure = Failure::Unavailable("Cannot open the Windows capture picker.");
            let run = || {
                // CC-70.03–04. Keep the owning D3D device alongside its
                // capture interface so the pool can recover a removed adapter.
                let mut active: Option<(ID3D11Device, IDirect3DDevice)> = None;
                let mut epoch = 0u64;
                let mut frequency = 0;
                // SAFETY: QPC writes one i64 to a live stack location.
                unsafe { QueryPerformanceFrequency(&mut frequency) }.map_err(|_| DEVICE)?;
                if frequency <= 0 {
                    return Err(DEVICE);
                }
                let selected = grant(config.target.clone());
                // WGC requires two D3D surfaces even with CPU encoding.
                let allocation = ResourceBudget {
                    gpu_bytes: budget.ram_bytes.min(256 << 20),
                    ..budget
                };
                open_windows_graphics_capture(
                    &screen.ctx,
                    &config,
                    &selected,
                    allocation,
                    0,
                    |job| {
                        let (tx, rx) = mpsc::sync_channel(1);
                        // SAFETY: create, pump and destroy a worker-owned picker
                        // window on one STA. No borrowed or foreground HWND.
                        std::thread::spawn(move || unsafe {
                            if RoInitialize(RO_INIT_SINGLETHREADED).is_err() {
                                return;
                            }
                            if let Ok(hwnd) = CreateWindowExW(
                                WS_EX_TOOLWINDOW,
                                w!("STATIC"),
                                w!("Content Creator Pro · Select a window or display"),
                                WS_CAPTION | WS_VISIBLE,
                                CW_USEDEFAULT,
                                CW_USEDEFAULT,
                                420,
                                64,
                                None,
                                None,
                                None,
                                None,
                            ) {
                                let operation = job(hwnd, &|init, h| init.Initialize(h));
                                if tx.send(operation.clone()).is_ok()
                                    && let Ok(op) = operation
                                {
                                    let mut msg = MSG::default();
                                    while matches!(
                                        op.Status(),
                                        Ok(windows_future::AsyncStatus::Started)
                                    ) {
                                        while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE)
                                            .as_bool()
                                        {
                                            let _ = TranslateMessage(&msg);
                                            DispatchMessageW(&msg);
                                        }
                                        std::thread::sleep(Duration::from_millis(10));
                                    }
                                }
                                let _ = DestroyWindow(hwnd);
                            }
                            RoUninitialize();
                        });
                        rx.recv().map_err(|_| PICKER)?
                    },
                    |_| {
                        // SAFETY: this MTA owns both interfaces. Every new
                        // device is checked before replacing the old pair.
                        if active.as_ref().is_none_or(|(raw, _)| unsafe {
                            raw.GetDeviceRemovedReason().is_err()
                        }) {
                            let mut replacement = None;
                            for driver in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] {
                                let mut raw = None;
                                if unsafe {
                                    D3D11CreateDevice(
                                        None, driver, HMODULE::default(),
                                        D3D11_CREATE_DEVICE_BGRA_SUPPORT, None,
                                        D3D11_SDK_VERSION, Some(&mut raw), None, None,
                                    )
                                }.is_err() {
                                    continue;
                                }
                                let Some(raw) = raw else { continue };
                                let Ok(dxgi) = raw.cast::<IDXGIDevice>() else { continue };
                                let Ok(device) = (unsafe {
                                    CreateDirect3D11DeviceFromDXGIDevice(&dxgi)
                                }).and_then(|d| d.cast::<IDirect3DDevice>()) else { continue };
                                replacement = Some((raw, device));
                                break;
                            }
                            active = replacement;
                            epoch = epoch.checked_add(1).ok_or(DEVICE)?;
                        }
                        let (_, device) = active.as_ref().ok_or(DEVICE)?;
                        Ok(WindowsDisplay {
                            source: Arc::new(selected.source.clone()),
                            scope_id: selected.scope_id.as_str().into(),
                            device: device.clone(),
                            display_epoch: epoch,
                            origin: [0, 0],
                            scale: 1.,
                            replacement_active: false,
                        })
                    },
                    |frame| {
                        // The mapped adapter converted SystemRelativeTime to
                        // nanoseconds. Subtract delivery and readback latency
                        // before joining picture to sound on the take clock.
                        let mut counter = 0;
                        // SAFETY: the output pointer is valid for one i64.
                        unsafe { QueryPerformanceCounter(&mut counter) }.map_err(|_| DEVICE)?;
                        let now = Instant::now();
                        let elapsed = i128::from(counter) * 1_000_000_000 / i128::from(frequency);
                        let age = elapsed - i128::from(frame.frame.pts.ticks);
                        let host = u64::try_from(age).ok()
                            .and_then(|ns| now.checked_sub(Duration::from_nanos(ns)))
                            .filter(|_| frame.frame.pts.ticks > 0)
                            .unwrap_or(frame.host);
                        Ok(Some(screen.picture(frame.descriptor, frame.frame, host, None)))
                    },
                )
            };
            // SAFETY: fresh worker thread, balanced after all owned COM drops.
            let result = if unsafe { RoInitialize(RO_INIT_MULTITHREADED) }.is_ok() {
                let result = run();
                unsafe { RoUninitialize() };
                result
            } else {
                Err(DEVICE)
            };
            if !screen.ctx.cancelled.load(Ordering::Acquire) {
                let reason = match result {
                    Err(Failure::Cancelled(_)) => "Selection cancelled.",
                    Err(Failure::Unavailable(message)) => message,
                    _ => "Windows capture ended. Select a source again.",
                };
                let _ = screen.failures.try_send((0, reason.into()));
            }
        });
    }
    #[cfg(target_os = "linux")]
    {
        if screen_enabled {
            let screen = feed.clone();
            let config = request.clone();
            std::thread::spawn(move || {
                let ctx = &screen.ctx;
                let selected = grant(config.target.clone());
                let portal = matches!(&config.target,DeviceChoice::Display(id)|DeviceChoice::Window(id) if id=="portal");
                // CC-74. Both Linux sources provide picture-local coordinates.
                // Bind metadata to this exact picture before it enters the
                // latest-frame slot. A dropped picture drops its position too.
                let tip = |frame:&VideoFrame, at:Option<[u32;2]>, hotspot:Option<[i32;2]>, shape:String, scale:f32| {
                    if !config.pointer_metadata {return Ok(None)}
                    let [x,y]=at.unwrap_or_default();
                    let [hx,hy]=hotspot.unwrap_or_default();
                    let area=Rect{origin:Point{x:0.,y:0.},width:frame.size[0] as f32,height:frame.size[1] as f32};
                    let sample=PointerSample{at:frame.pts, tip:Point{x:x as f32,y:y as f32},
                        hotspot:Point{x:hx as f32,y:hy as f32},shape:if at.is_some(){shape}else{"hidden".into()},scale,click:None};
                    let packet=CapturePacket{stream:0,pts:frame.pts,media:PacketData::Pointer(sample)};
                    creator_capture_api::cc_074::collect_pointer_samples(ctx,&selected,area,&[packet]).map(|mut batch|batch.pop())
                };
                let mut last_hotspot=None;
                let result = if portal {
                    creator_capture_api::cc_067::open_wayland_portal_stream(
                        ctx,
                        &config,
                        &selected,
                        budget,
                        0,
                        None,
                        |frame| {
                            if frame.hotspot.is_some() || frame.discontinuity {last_hotspot=frame.hotspot;}
                            let pointer=if frame.cursor_mode==4 {
                                tip(&frame.frame,frame.pointer,last_hotspot,"portal".into(),frame.geometry.scale)?
                            }else{None};
                            Ok(Some(screen.picture(frame.descriptor,frame.frame,frame.host,pointer)))
                        },
                    )
                    .map(|_| ())
                } else {
                    creator_capture_api::cc_068::open_x11_drawable(
                        ctx, &config, &selected, budget, 0, start, None,
                    )
                    .and_then(|mut read| {
                        let mut spare = Vec::new();
                        let interval =
                            Duration::from_secs_f64(1. / config.profile.fps.numerator.get() as f64);
                        while !ctx.cancelled.load(Ordering::Acquire) {
                            let next = Instant::now() + interval;
                            if let Some((desc, geometry, packet, mouse)) = read(ctx, &selected, &mut spare)?
                                && let PacketData::Image(frame) = packet.media
                            {
                                let pointer=tip(&frame,mouse.pointer,mouse.sprite.map(|s|s.1),
                                    mouse.sprite.map_or_else(||"arrow".into(),|s|format!("xfixes-{}",s.0)),geometry.scale)?;
                                spare = screen.picture(desc, frame, Instant::now(),pointer);
                            }
                            std::thread::sleep(next.saturating_duration_since(Instant::now()));
                        }
                        Ok(())
                    })
                };
                if !ctx.cancelled.load(Ordering::Acquire) {
                    let message=match result{
                    Err(Failure::Cancelled(_))=>"Selection cancelled.".into(),
                    Err(Failure::Unavailable(reason)) if reason.contains('·')=>reason.to_owned(),
                    _ if portal=>"Screen sharing ended. Check portal permissions and PipeWire, then retry.".into(),
                    _=>"X11 capture unavailable or the selected source closed. Select a display or window again.".into(),
                };
                    let _ = screen.failures.try_send((0, message));
                }
            });
        }
        for device in request.extra_devices.iter().cloned() {
            let feed = feed.clone();
            std::thread::spawn(move || {
                use creator_capture_api::cc_069::{LinuxInput, open_linux_av_sources};
                let (id, label) = match device {
                    DeviceChoice::Camera(_) => (3, "Camera"),
                    DeviceChoice::Microphone(_) => (1, "Microphone"),
                    _ => (2, "Computer sound"),
                };
                let grants = [grant(device.clone())];
                let _ = open_linux_av_sources(
                    &feed.ctx,
                    &[device],
                    &grants,
                    1,
                    budget,
                    false,
                    Duration::from_secs(6),
                    |input| {
                        if let LinuxInput::Data {
                            descriptor,
                            media,
                            host,
                            ..
                        } = input
                        {
                            match media {
                                PacketData::Image(frame) => {
                                    let owned = VideoFrame {
                                        pts: frame.pts,
                                        size: frame.size,
                                        stride: frame.stride,
                                        format: frame.format.clone(),
                                        color_space: frame.color_space.clone(),
                                        pixels: std::mem::take(&mut frame.pixels),
                                    };
                                    frame.pixels = feed.picture(descriptor.clone(), owned, host, None);
                                }
                                PacketData::Sound(audio) => {
                                    feed.sound(
                                        descriptor.clone(),
                                        AudioBuffer {
                                            pts: audio.pts,
                                            sample_rate: audio.sample_rate,
                                            channels: audio.channels,
                                            samples: audio.samples.clone(),
                                        },
                                        host,
                                    )?;
                                }
                                _ => {}
                            }
                        }
                        Ok(true)
                    },
                );
                if !feed.ctx.cancelled.load(Ordering::Acquire) {
                    let _=feed.failures.try_send((id,format!("{label} stopped or is unavailable. Check permissions, select another device or turn it off.")));
                }
            });
        }
    }
    #[cfg(target_os = "macos")]
    if screen_enabled {
        let feed = feed.clone();
        let config = request.clone();
        std::thread::spawn(move || {
            use creator_capture_api::cc_072::{MacMedia, MacSelection, open_screen_capture_kit};
            let screen = grant(config.target.clone());
            let system = grant(DeviceChoice::SystemAudio("system".into()));
            let selected = MacSelection {
                screen_index: 0,
                owner_pid: _owner,
                controls_pid: Some(_editor_pid),
                system: config
                    .extra_devices
                    .contains(&system.source)
                    .then_some((2, &system)),
                replacement_live: &false.into(),
            };
            // Reuse only the previous owned picture. The borrowed surface
            // and its read lock never enter the encoder's mailbox.
            let mut data = Vec::new();
            let result =
                open_screen_capture_kit(&feed.ctx, &config, &screen, budget, selected, |sample| {
                    match sample.media {
                        MacMedia::Screen { pixels, .. } => {
                            let guard = pixels
                                .lock_read_only()
                                .map_err(|_| Failure::Unavailable("CC-72"))?;
                            // SAFETY: CC-72 verified one non-planar BGRA surface.
                            // The retained, completed SC sample and read lock outlive
                            // this copy. No alias is mutable or escapes the callback.
                            let src =
                                unsafe { guard.as_slice() }.ok_or(Failure::Unavailable("CC-72"))?;
                            let stride = pixels.width().checked_mul(4).ok_or(Failure::Invalid("CC-72"))?;
                            let size = stride.checked_mul(pixels.height()).ok_or(Failure::Invalid("CC-72"))?;
                            let pitch = guard.bytes_per_row();
                            if stride == 0 || pitch < stride || size == 0 {
                                return Err(Failure::Invalid("CC-72"));
                            }
                            data.clear();
                            data.try_reserve(size).map_err(|_| Failure::Unavailable("CC-72"))?;
                            for row in src
                                .chunks_exact(pitch)
                                .take(pixels.height())
                            {
                                data.extend_from_slice(&row[..stride]);
                            }
                            if data.len() != size {
                                return Err(Failure::Invalid("CC-72"));
                            }
                            drop(guard);
                            data = feed.picture(
                                sample.descriptor.clone(),
                                VideoFrame {
                                    pts: sample.pts,
                                    size: [pixels.width() as u32, pixels.height() as u32],
                                    stride,
                                    format: "bgra8".into(),
                                    color_space: "srgb".into(),
                                    pixels: std::mem::take(&mut data),
                                },
                                sample.host, None,
                            );
                        }
                        MacMedia::System(audio) => feed.sound(
                            sample.descriptor.clone(),
                            AudioBuffer {
                                pts: audio.pts,
                                sample_rate: audio.sample_rate,
                                channels: audio.channels,
                                samples: audio.samples.clone(),
                            },
                            sample.host,
                        )?,
                    }
                    Ok(true)
                });
            if !feed.ctx.cancelled.load(Ordering::Acquire) {
                let reason = match result {
                    Err(Failure::Invalid(_)) => "The selected Mac screen or audio format changed. Select the source again.",
                    Err(Failure::Unavailable(reason)) if reason != "CC-72" => reason,
                    _ => "Mac screen or sound stream ended. Check Screen Recording permissions.",
                };
                let _ = feed.failures.try_send((0, reason.into()));
            }
        });
    }
    #[cfg(any(windows, target_os = "macos"))]
    {
        let devices = request.extra_devices.iter().cloned().chain(
            (cfg!(windows) && screen_enabled && matches!(request.target, DeviceChoice::Display(_)))
                .then(|| request.target.clone()),
        );
        for source in devices {
            let feed = feed.clone();
            let ffmpeg = _ffmpeg.to_owned();
            let fps = request.profile.fps.numerator.get();
            let index = match &source {
                DeviceChoice::Microphone(_) => 1,
                DeviceChoice::SystemAudio(_) => 2,
                DeviceChoice::Camera(_) => 3,
                _ => 0,
            };
            #[cfg(target_os = "macos")]
            if index == 2 {
                continue;
            }
            std::thread::spawn(move || {
                let run = || -> Result<()> {
                    let audio = matches!(index, 1 | 2);
                    let rate = Rate {
                        numerator: NonZeroU32::new(if audio { 48000 } else { fps }).unwrap(),
                        denominator: NonZeroU32::MIN,
                    };
                    let mut desc = StreamDescriptor {
                        index,
                        device: Some(source.clone()),
                        codec: if audio { "f32le" } else { "bgra8" }.into(),
                        time_base: rate,
                        geometry: None,
                    };
                    let mut cmd = Command::new(&ffmpeg);
                    cmd.args(["-nostdin", "-loglevel", "error"]);
                    let selected = grant(source.clone());
                    #[cfg(windows)]
                    if let DeviceChoice::Display(id) = &source {
                        if id != "desktop" {
                            return Err("Unknown desktop.".into());
                        }
                        cmd.args([
                            "-f",
                            "gdigrab",
                            "-framerate",
                            &fps.to_string(),
                            "-i",
                            "desktop",
                        ]);
                    } else {
                        let sink = feed.clone();
                        let mut descriptor = desc.clone();
                        let stream = creator_capture_api::cc_071::open_wasapi_and_camera(
                            &feed.ctx,
                            &selected,
                            &mut cmd,
                            move |block, host| {
                                descriptor.time_base = block.pts.rate;
                                let result = sink.sound(descriptor.clone(), block, host);
                                if result.is_err() {
                                    let _ = sink
                                        .failures
                                        .try_send((index, "Audio input overflow.".into()));
                                }
                                result
                            },
                            {
                                let failures = feed.failures.clone();
                                move || {
                                    let _ = failures
                                        .try_send((index, "Audio endpoint disconnected.".into()));
                                }
                            },
                        )
                        .map_err(|_| "Check the selected Windows endpoint and permissions.")?;
                        if let Some(_stream) = stream {
                            while !feed.ctx.cancelled.load(Ordering::Acquire) {
                                std::thread::sleep(Duration::from_millis(20));
                            }
                            return Ok(());
                        }
                    }
                    #[cfg(target_os = "macos")]
                    creator_capture_api::cc_073::open_avfoundation_devices(
                        &feed.ctx, &selected, &mut cmd,
                    )
                    .map_err(|_| "Check macOS camera and microphone permissions.")?;
                    let (w, h) = if index == 0 {
                        (1920, 1080)
                    } else {
                        (1280, 720)
                    };
                    if audio {
                        cmd.args(["-vn", "-ar", "48000", "-ac", "2", "-f", "f32le"]);
                    } else {
                        cmd.args(["-an","-vf",&format!("scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2"),"-pix_fmt","bgra","-f","rawvideo"]);
                        desc.geometry = Some(Rect {
                            origin: Point { x: 0., y: 0. },
                            width: w as f32,
                            height: h as f32,
                        });
                    }
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        cmd.creation_flags(0x08000000);
                    }
                    let mut inputs = feed.inputs.lock().unwrap();
                    if feed.ctx.cancelled.load(Ordering::Acquire) {
                        return Ok(());
                    }
                    let mut child = Process(
                        cmd.arg("pipe:1")
                            .stdin(Stdio::null())
                            .stderr(Stdio::null())
                            .stdout(Stdio::piped())
                            .spawn()
                            .map_err(|e| e.to_string())?,
                    );
                    let mut pipe = child.0.stdout.take().unwrap();
                    inputs.push(child);
                    drop(inputs);
                    let mut bytes = Vec::new();
                    let mut ticks = 0;
                    while !feed.ctx.cancelled.load(Ordering::Acquire) {
                        bytes.resize(if audio { 480 * 8 } else { w * h * 4 }, 0);
                        pipe.read_exact(&mut bytes).map_err(|_|"Capture device stopped. Check permissions and device availability.")?;
                        let pts = Timestamp { ticks, rate };
                        if audio {
                            let samples = bytes
                                .chunks_exact(4)
                                .map(|v| f32::from_le_bytes(v.try_into().unwrap()))
                                .collect();
                            feed.sound(
                                desc.clone(),
                                AudioBuffer {
                                    pts,
                                    sample_rate: rate.numerator,
                                    channels: 2,
                                    samples,
                                },
                                Instant::now(),
                            )
                            .map_err(|_| "Audio input overflow.")?;
                            ticks += 480;
                        } else {
                            bytes = feed.picture(
                                desc.clone(),
                                VideoFrame {
                                    pts,
                                    size: [w as u32, h as u32],
                                    stride: w * 4,
                                    format: "bgra8".into(),
                                    color_space: "srgb".into(),
                                    pixels: bytes,
                                },
                                Instant::now(), None,
                            );
                            ticks += 1;
                        }
                    }
                    Ok(())
                };
                if let Err(e) = run() {
                    let _ = feed.failures.try_send((index, e));
                }
            });
        }
    }
}
