//! CC-70 · Capture desktop windows through Windows.Graphics.Capture
//! Assignment: planning/tickets/CC-70.md
//! Prerequisites: CC-63, CC-65, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

#[cfg(windows)]
use windows::{
    Graphics::{Capture::GraphicsCaptureItem, DirectX::Direct3D11::IDirect3DDevice},
    Win32::{Foundation::HWND, UI::Shell::IInitializeWithWindow},
};

/// CC-70.01. Dispatch this job to the app's window thread. Supply its live
/// HWND and the host's scoped IInitializeWithWindow::Initialize binding.
/// Return the operation immediately, without waiting for the user.
#[cfg(windows)]
pub type WindowsPickerJob = Box<
    dyn FnOnce(
            HWND,
            &dyn Fn(&IInitializeWithWindow, HWND) -> windows::core::Result<()>,
        ) -> Result<windows_future::IAsyncOperation<GraphicsCaptureItem>, Failure>
        + Send,
>;

/// CC-70.03, .05–06. Worker-local snapshot for the picked item. Advance
/// display_epoch on a monitor change even if size and scale stay the same.
/// The host retains the D3D device and publishes a new one after device loss.
#[cfg(windows)]
#[derive(PartialEq)]
pub struct WindowsDisplay {
    /// Confirm the picked item against the trusted host grant before returning
    /// this snapshot. A title alone is not a stable production identity.
    pub source: std::sync::Arc<DeviceChoice>,
    pub scope_id: std::sync::Arc<str>,
    pub device: IDirect3DDevice,
    pub display_epoch: u64,
    pub origin: [i32; 2],
    pub scale: f32,
    pub replacement_active: bool,
}

/// CC-70.02–06. Owned, tightly packed pixels. Pair the original source
/// timestamp with host in CC-66, before mapping to pause-adjusted time.
pub struct WindowsFrame {
    pub descriptor: StreamDescriptor,
    pub geometry: crate::cc_065::CaptureGeometry,
    pub frame: VideoFrame,
    pub host: std::time::Instant,
    pub sequence: u64,
    pub discontinuity: bool,
    pub embedded_cursor: bool,
}

/// CC-70 · Capture desktop windows through Windows.Graphics.Capture
///
/// Use the native picker and managed frame pool for consented Windows screen and application capture.
///
/// A selected display or window remains correctly framed under resize, DPI changes and device loss.
///
/// # Implementation checklist
/// - [ ] `CC-70.01` Check OS capability and attach the picker to the application HWND.
/// - [ ] `CC-70.02` Copy or retain each frame safely and return pool buffers promptly.
/// - [ ] `CC-70.03` Recreate the pool on geometry or display-device changes.
/// - [ ] `CC-70.04` Convert SystemRelativeTime to the common clock.
/// - [ ] `CC-70.05` Respect the granted capture bounds.
/// - [ ] `CC-70.06` Disable the system cursor only when a replacement path is active.
///
/// # Required behavior and failure handling
/// Move a window between monitors with different scaling, revoke access and unplug a display. Verify frame ownership, timing, cursor count and an actionable interruption state.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// Run on a WinRT capture worker. The grant names a single picker transaction.
/// The UI binds the picker to its owner. Windows alone chooses the source.
/// Read the latest authorized display snapshot for that exact item, returning
/// an interruption if the host grant is revoked. The consumer returns storage
/// for reuse or None to stop. No API surface may escape to the consumer.
pub fn open_windows_graphics_capture(
    ctx: &TaskContext,
    request: &CaptureConfig,
    grant: &CaptureGrant,
    budget: ResourceBudget,
    stream_index: u32,
    #[cfg(windows)] dispatch: impl FnOnce(
        WindowsPickerJob,
    ) -> Result<
        windows_future::IAsyncOperation<GraphicsCaptureItem>,
        Failure,
    >,
    #[cfg(windows)] mut display: impl FnMut(&GraphicsCaptureItem) -> Result<WindowsDisplay, Failure>,
    mut accept: impl FnMut(WindowsFrame) -> Result<Option<Vec<u8>>, Failure>,
) -> Result<StreamDescriptor, Failure> {
    const INVALID: Failure = Failure::Invalid("CC-70");
    const CANCEL: Failure = Failure::Cancelled("CC-70");
    const LOST: Failure = Failure::Unavailable("CC-70");
    let check = || {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(CANCEL);
        }
        if grant.expiry.is_some_and(|t| t <= SystemTime::now()) {
            return Err(LOST);
        }
        Ok(())
    };
    check()?;
    if !matches!(&request.target, DeviceChoice::Display(s) | DeviceChoice::Window(s) if !s.trim().is_empty())
        || request.target != grant.source
        || grant.scope_id.trim().is_empty()
        || request.profile.width == 0
        || request.profile.height == 0
        || budget.threads == 0
        || budget.ram_bytes == 0
        || budget.gpu_bytes == 0
    {
        return Err(INVALID);
    }
    #[cfg(not(windows))]
    {
        let _ = (stream_index, &mut accept);
        Err(LOST)
    }
    #[cfg(windows)]
    {
        use std::{
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
                mpsc,
            },
            time::{Duration, Instant},
        };
        use windows::{
            Foundation::TypedEventHandler,
            Graphics::{
                Capture::{
                    Direct3D11CaptureFramePool as Pool, GraphicsCapturePicker,
                    GraphicsCaptureSession,
                },
                DirectX::DirectXPixelFormat,
                Imaging::{BitmapPixelFormat, SoftwareBitmap},
                SizeInt32,
            },
            Storage::Streams::{Buffer, DataReader},
            Win32::Foundation::E_NOINTERFACE,
            core::{IInspectable, Interface},
        };
        use windows_future::{AsyncOperationCompletedHandler, AsyncStatus};
        const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
        const TICK: Duration = Duration::from_millis(10);
        const INTERRUPTED: Failure =
            Failure::Unavailable("CC-70 · Source closed or access ended. Select the source again.");
        const OWNER: Failure =
            Failure::Unavailable("CC-70.01 · Check Graphics Capture support and the picker owner.");
        const DEVICE: Failure =
            Failure::Unavailable("CC-70.03 · Refresh the display device and restart capture.");
        const BOUNDS: Failure =
            Failure::Unavailable("CC-70.05 · Check the source size and capture memory budget.");
        const CURSOR: Failure =
            Failure::Unavailable("CC-70.06 · Switch to the embedded Windows cursor.");

        // CC-70.01. Only the dispatcher touches the live window. Cancellation
        // while the native chooser is open must not leave a background grant.
        if !GraphicsCaptureSession::IsSupported().map_err(|_| OWNER)? {
            return Err(OWNER);
        }
        let operation = dispatch(Box::new(|hwnd, initialize| {
            if hwnd.0.is_null() {
                return Err(OWNER);
            }
            let picker = GraphicsCapturePicker::new().map_err(|_| OWNER)?;
            let binding = picker.cast::<IInitializeWithWindow>().map_err(|_| OWNER)?;
            initialize(&binding, hwnd).map_err(|_| OWNER)?;
            picker.PickSingleItemAsync().map_err(|_| OWNER)
        }))?;
        let selection = loop {
            if let Err(error) = check() {
                let _ = operation.Cancel();
                return Err(error);
            }
            match operation.Status().map_err(|_| OWNER)? {
                AsyncStatus::Started => std::thread::park_timeout(TICK),
                AsyncStatus::Canceled => break Err(CANCEL),
                AsyncStatus::Completed => {
                    // A successful WinRT call returning null is a dismissed picker.
                    break operation
                        .GetResults()
                        .map_err(|e| if e.code().is_ok() { CANCEL } else { OWNER });
                }
                _ => break Err(OWNER),
            }
        };
        let _ = operation.Close();
        let item = selection?;
        check()?;

        // CC-70.02–03. Two GPU surfaces plus one software bitmap, one
        // reusable IBuffer and one owned output. Never size from a profile.
        let admit = |size: SizeInt32| {
            let bytes = u32::try_from(size.Width)
                .ok()
                .and_then(|w| w.checked_mul(u32::try_from(size.Height).ok()?))
                .and_then(|n| n.checked_mul(4))
                .filter(|n| {
                    *n != 0
                        && *n as u64 <= budget.gpu_bytes / 2
                        && *n as u64 <= budget.ram_bytes / 3
                        && *n as u64 <= isize::MAX as u64
                })
                .ok_or(BOUNDS)?;
            Ok::<_, Failure>(bytes)
        };
        let mut snapshot = || {
            let view = display(&item)?;
            if *view.source != grant.source || view.scope_id.as_ref() != grant.scope_id {
                return Err(Failure::Unavailable(
                    "CC-70.05 · Choose the authorized capture source again.",
                ));
            }
            if !view.scale.is_finite()
                || view.scale <= 0.0
                || (view.replacement_active && !request.pointer)
            {
                return Err(INVALID);
            }
            Ok(view)
        };
        let mut active = snapshot()?;
        let mut size = item.Size().map_err(|_| INTERRUPTED)?;
        let mut bytes = admit(size)?;
        let (wake, ready) = mpsc::sync_channel(1);
        let closed = Arc::new(AtomicBool::new(false));
        let revoked = closed.clone();
        let notify = wake.clone();
        let closed_token = item
            .Closed(
                &TypedEventHandler::<GraphicsCaptureItem, IInspectable>::new(move |_, _| {
                    revoked.store(true, Ordering::Release);
                    let _ = notify.try_send(());
                    Ok(())
                }),
            )
            .map_err(|_| INTERRUPTED)?;
        let live = || {
            check()?;
            if closed.load(Ordering::Acquire) {
                Err(INTERRUPTED)
            } else {
                Ok(())
            }
        };
        let mut pool_guard = None;
        let mut arrived_token = None;
        let mut session_guard = None;
        // Protect the native session even if the downstream consumer unwinds.
        // Resume the original panic only after detaching and closing everything.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            live()?;
            let pool = pool_guard.insert(
                Pool::CreateFreeThreaded(&active.device, FORMAT, 2, size).map_err(|_| DEVICE)?,
            );
            arrived_token = Some(
                pool.FrameArrived(&TypedEventHandler::<Pool, IInspectable>::new(
                    move |_, _| {
                        // One wake is sufficient. The worker drains the native queue.
                        let _ = wake.try_send(());
                        Ok(())
                    },
                ))
                .map_err(|_| DEVICE)?,
            );
            let session =
                session_guard.insert(pool.CreateCaptureSession(&item).map_err(|_| INTERRUPTED)?);
            // CC-70.06. Older systems always embed the cursor. They may
            // capture only when no replacement would create a duplicate.
            let cursor = |replacement: bool| {
                match session.IsCursorCaptureEnabled() {
                    Ok(enabled) if enabled == replacement => {
                        session
                            .SetIsCursorCaptureEnabled(!replacement)
                            .map_err(|_| CURSOR)?;
                        if session.IsCursorCaptureEnabled().map_err(|_| CURSOR)? == replacement {
                            return Err(CURSOR);
                        }
                    }
                    Ok(_) => {}
                    Err(e) if e.code() == E_NOINTERFACE && !replacement => {}
                    Err(_) => return Err(CURSOR),
                }
                Ok(())
            };
            cursor(active.replacement_active)?;
            let mut staging = Some(Buffer::Create(bytes).map_err(|_| BOUNDS)?);
            let mut pixels = Vec::new();
            let mut sequence = 0u64;
            let mut last = None;
            let mut gap = false;
            let mut next_size = size;
            let mut drain = false;
            let rate = Rate {
                numerator: NonZeroU32::new(1_000_000_000).ok_or(INVALID)?,
                denominator: NonZeroU32::MIN,
            };
            live()?;
            session.StartCapture().map_err(|_| INTERRUPTED)?;
            loop {
                live()?;
                if !drain {
                    match ready.recv_timeout(TICK) {
                        Ok(()) => drain = true,
                        Err(mpsc::RecvTimeoutError::Timeout) => {}
                        Err(_) => return Err(INTERRUPTED),
                    }
                    live()?;
                }
                let view = snapshot()?;
                // The content's origin may move every frame during a drag.
                // Only layout, display, device or cursor transitions invalidate
                // the pool. Never restart the picker or widen the granted item.
                active.origin = view.origin;
                if next_size != size || view != active {
                    let n = admit(next_size)?;
                    if active.replacement_active != view.replacement_active {
                        cursor(view.replacement_active)?;
                    }
                    if n != bytes {
                        drop(staging.take());
                        pixels = Vec::new();
                        staging = Some(Buffer::Create(n).map_err(|_| BOUNDS)?);
                    }
                    pool.Recreate(&view.device, FORMAT, 2, next_size)
                        .map_err(|_| DEVICE)?;
                    size = next_size;
                    bytes = n;
                    active = view;
                    gap = sequence != 0;
                    drain = false;
                    continue;
                }
                if !drain {
                    continue;
                }
                let source = match pool.TryGetNextFrame() {
                    Ok(frame) => frame,
                    Err(e) if e.code().is_ok() => {
                        // windows-rs represents a null COM result as Error::empty().
                        drain = false;
                        continue;
                    }
                    Err(_) if snapshot()?.device != active.device => continue,
                    Err(_) => return Err(DEVICE),
                };
                let host = Instant::now();
                // CC-70.02, .04–05. A resized surface can contain clipped
                // content or stale padding. Discard it in full, then recreate
                // only after the old lease has been returned to the pool.
                let mut readback_owns_lease = false;
                let copied = (|| {
                    let content = source.ContentSize().map_err(|_| INTERRUPTED)?;
                    if content != size {
                        if content.Width > 0 && content.Height > 0 {
                            next_size = content;
                        }
                        return Ok(None);
                    }
                    let ticks = source
                        .SystemRelativeTime()
                        .map_err(|_| INTERRUPTED)?
                        .Duration
                        .checked_mul(100)
                        .filter(|t| *t >= 0)
                        .ok_or(INVALID)?;
                    let surface = source.Surface().map_err(|_| DEVICE)?;
                    let info = surface.Description().map_err(|_| DEVICE)?;
                    if info.Width != content.Width
                        || info.Height != content.Height
                        || info.Format != FORMAT
                    {
                        return Err(BOUNDS);
                    }
                    // Return the lease on completion, never while the GPU
                    // may still be reading it. Cancellation is asynchronous.
                    // The closure retains the frame even if this worker exits.
                    let op =
                        SoftwareBitmap::CreateCopyFromSurfaceAsync(&surface).map_err(|_| DEVICE)?;
                    let lease = source.clone();
                    let (finish, done) = mpsc::sync_channel(1);
                    let release =
                        AsyncOperationCompletedHandler::<SoftwareBitmap>::new(move |_, _| {
                            let _ = finish.try_send(lease.Close().is_ok());
                            Ok(())
                        });
                    if op.SetCompleted(&release).is_err() {
                        let _ = op.Cancel();
                        return Err(DEVICE);
                    }
                    readback_owns_lease = true;
                    loop {
                        match done.recv_timeout(TICK) {
                            Ok(true) => break,
                            Ok(false) | Err(mpsc::RecvTimeoutError::Disconnected) => {
                                return Err(DEVICE);
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {
                                match live().and_then(|_| snapshot()) {
                                    Ok(view) if view.device == active.device => {}
                                    Ok(_) => {
                                        // A removed adapter can stall the transfer.
                                        // Cancel its read and rebind only once the
                                        // lease has been returned by the callback.
                                        let _ = op.Cancel();
                                    }
                                    Err(error) => {
                                        let _ = op.Cancel();
                                        return Err(error);
                                    }
                                }
                            }
                        }
                    }
                    let result = op.GetResults();
                    let _ = op.Close();
                    let bitmap = result.map_err(|_| DEVICE)?;
                    Ok::<_, Failure>(Some((ticks, bitmap)))
                })();
                let returned = if readback_owns_lease {
                    Ok(())
                } else {
                    source.Close()
                };
                drop(source);
                if returned.is_err() {
                    if let Ok(Some((_, bitmap))) = copied {
                        let _ = bitmap.Close();
                    }
                    return Err(DEVICE);
                }
                if copied.as_ref().err() == Some(&DEVICE) && snapshot()?.device != active.device {
                    continue;
                }
                let Some((ticks, bitmap)) = copied? else {
                    gap = sequence != 0;
                    continue;
                };
                let buffer = staging.as_ref().ok_or(BOUNDS)?;
                let transfer = (|| {
                    live()?;
                    if bitmap.PixelWidth().map_err(|_| DEVICE)? != size.Width
                        || bitmap.PixelHeight().map_err(|_| DEVICE)? != size.Height
                        || bitmap.BitmapPixelFormat().map_err(|_| DEVICE)?
                            != BitmapPixelFormat::Bgra8
                    {
                        return Err(BOUNDS);
                    }
                    buffer.SetLength(bytes).map_err(|_| BOUNDS)?;
                    bitmap.CopyToBuffer(buffer).map_err(|_| DEVICE)?;
                    if buffer.Length().map_err(|_| DEVICE)? != bytes {
                        return Err(BOUNDS);
                    }
                    Ok(())
                })();
                let released = bitmap.Close();
                // A device can disappear after readback starts. Only the
                // same authorized item's replacement may resume capture.
                if (transfer.as_ref().err() == Some(&DEVICE) || released.is_err())
                    && snapshot()?.device != active.device
                {
                    gap = sequence != 0;
                    continue;
                }
                transfer?;
                released.map_err(|_| DEVICE)?;
                let length = bytes as usize;
                if pixels.len() < length {
                    pixels
                        .try_reserve_exact(length - pixels.len())
                        .map_err(|_| BOUNDS)?;
                }
                // Avoid clearing or zeroing an already-sized worker buffer on
                // every frame. ReadBytes must replace the complete slice.
                pixels.resize(length, 0);
                let reader = DataReader::FromBuffer(buffer).map_err(|_| DEVICE)?;
                let read = reader.ReadBytes(&mut pixels);
                let finished = reader.Close();
                read.and(finished).map_err(|_| DEVICE)?;

                let mut current = snapshot()?;
                // Preserve the origin observed at acquisition, even if the
                // user keeps dragging the window while the GPU copy runs.
                current.origin = active.origin;
                if current != active {
                    gap = sequence != 0;
                    continue;
                }
                let [width, height] = [size.Width as u32, size.Height as u32];
                let descriptor = StreamDescriptor {
                    index: stream_index,
                    device: Some((*active.source).clone()),
                    codec: "bgra8".into(),
                    time_base: rate,
                    geometry: Some(Rect {
                        origin: Point {
                            x: active.origin[0] as f32,
                            y: active.origin[1] as f32,
                        },
                        width: width as f32,
                        height: height as f32,
                    }),
                };
                let geometry = crate::cc_065::CaptureGeometry {
                    native: [width, height],
                    origin: active.origin,
                    scale: active.scale,
                    crop: [0, 0, width, height],
                    rotation: 0,
                };
                let frame = VideoFrame {
                    pts: Timestamp { ticks, rate },
                    size: geometry.native,
                    stride: width as usize * 4,
                    format: "bgra8".into(),
                    color_space: "srgb".into(),
                    pixels,
                };
                live()?;
                let storage = accept(WindowsFrame {
                    descriptor: descriptor.clone(),
                    geometry,
                    frame,
                    host,
                    sequence,
                    discontinuity: gap || last.is_some_and(|t| ticks <= t),
                    embedded_cursor: !active.replacement_active,
                })?;
                live()?;
                let Some(storage) = storage else {
                    return Ok(descriptor);
                };
                if storage.capacity() as u64 > budget.ram_bytes - 2 * bytes as u64 {
                    return Err(BOUNDS);
                }
                pixels = storage;
                last = Some(ticks);
                sequence = sequence.checked_add(1).ok_or(INTERRUPTED)?;
                gap = false;
            }
        }));
        // All normal, interrupted and failed paths revoke handlers and
        // explicitly close both WinRT objects before returning to the worker.
        let mut released = true;
        if let (Some(pool), Some(token)) = (&pool_guard, arrived_token) {
            released &= pool.RemoveFrameArrived(token).is_ok();
        }
        if let Some(session) = session_guard {
            released &= session.Close().is_ok();
        }
        if let Some(pool) = pool_guard {
            released &= pool.Close().is_ok();
        }
        released &= item.RemoveClosed(closed_token).is_ok();
        let result = match result {
            Ok(outcome) => outcome,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        if !released && result.is_ok() {
            return Err(INTERRUPTED);
        }
        result
    }
}
