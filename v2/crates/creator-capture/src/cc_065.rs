//! CC-65 · Persist independent stream packets and geometry events
//! Assignment: planning/tickets/CC-65.md
//! Prerequisites: CC-27, CC-63

use creator_contracts::{Failure, TaskContext, domain::*};

use crate::cc_077::{CaptureArchive, JournalAction, recover_take_fragments};
use serde::{Deserialize, Serialize};

/// CC-65.03. Native, unrotated pixels. Crop is [x, y, width, height] in those
/// pixels. The virtual-desktop origin may be negative. Apply crop before rotation.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct CaptureGeometry {
    pub native: [u32; 2],
    pub origin: [i32; 2],
    pub scale: f32,
    pub crop: [u32; 4],
    pub rotation: u16,
}

/// CC-65.01–05. The worker transfers ownership, including the sample buffer.
/// Sequence numbers are zero-based per track. Supply a geometry on the first
/// picture/pointer and on changes. Reconnects may also replace the device.
/// Project time is the pause-adjusted CC-66 coordinate, never a wall time.
pub struct AcquiredPacket {
    pub take_id: String,
    pub clock_id: u64,
    pub sequence: u64,
    pub duration_ticks: u64,
    pub project_time: Timestamp,
    pub discontinuity: bool,
    pub replacement: Option<DeviceChoice>,
    pub geometry: Option<CaptureGeometry>,
    pub packet: CapturePacket,
}

/// CC-65.04. A pointer is an independent metadata track, with no capture device.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Source {
    Display(String),
    Window(String),
    Camera(String),
    Microphone(String),
    SystemAudio(String),
    Pointer,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub index: u32,
    pub source: Source,
    pub codec: String,
    pub units: [u32; 2],
    pub bounds: Option<[f32; 4]>,
}

/// CC-65.02. All stored pictures are independently decodable. No driver
/// handles or borrowed memory outlive the call. PCM is little-endian f32.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SampleKind {
    Picture {
        format: String,
        color: String,
        stride: u64,
    },
    Audio {
        rate: u32,
        channels: u16,
    },
    Geometry,
    Pointer {
        tip: [f32; 2],
        hotspot: [f32; 2],
        shape: String,
        scale: f32,
        click: Option<bool>,
    },
}

/// CC-65.05. Missing sequence numbers and elapsed ticks are separate
/// measurements. A new clock has no meaningful delta against the old clock.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub stream: u32,
    pub sequence: u64,
    pub at_ns: u64,
    pub missing_packets: u64,
    pub missing_ticks: u64,
    pub reset: bool,
    pub clock_id: u64,
    pub source: Option<Source>,
    pub geometry: Option<CaptureGeometry>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PacketRecord {
    pub stream: u32,
    pub clock_id: u64,
    pub sequence: u64,
    pub pts: i64,
    pub duration_ticks: u64,
    pub project_ns: u64,
    pub discontinuity: bool,
    pub geometry: Option<CaptureGeometry>,
    pub change: Option<Change>,
    pub kind: SampleKind,
    pub offset: u64,
    pub bytes: u64,
    pub crc32: u32,
    /// CC-65.02. Byte lengths in successive independent 256 KiB picture
    /// blocks. A full-length block is literal. Empty means a raw packet.
    pub blocks: Vec<u32>,
    pub decoded_bytes: u64,
}

#[derive(Clone)]
pub(crate) struct Cursor {
    pub clock: u64,
    pub sequence: u64,
    pub end: Option<i64>,
    pub pts: i64,
    pub at: u64,
    pub geometry: Option<CaptureGeometry>,
    pub source: Source,
}

/// CC-65 · Persist independent stream packets and geometry events
///
/// Define a common take manifest and typed packets so native backends can change geometry or recover devices without losing media identity.
///
/// Each camera, screen, mic, system and pointer source can be edited independently with its timing and capture context intact.
///
/// # Implementation checklist
/// - [ ] `CC-65.01` Tag packets with take, stream and clock IDs, timestamp units, PTS, duration, sequence and discontinuity.
/// - [ ] `CC-65.02` Own and release buffers deterministically.
/// - [ ] `CC-65.03` Record native dimensions, display origin, scale, crop, rotation and geometry-change times.
/// - [ ] `CC-65.04` Store separate stream descriptors and optional composed file identity.
/// - [ ] `CC-65.05` Keep an explicit ledger of gaps, dropped frames and source changes.
/// - [ ] `CC-65.06` Validate packet integrity before publication.
///
/// # Required behavior and failure handling
/// Replay mixed-DPI window moves, a reconnect and a missing sequence number. Verify correct geometry for each packet, reported gaps and no buffer reuse before release.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-65.01–06. Run on the capture writer, never the callback or UI thread.
/// The take and units are stored once per fragment. Packet offsets point
/// directly at independent payloads. Only CC-77 can publish a sealed fragment.
pub fn persist_take_packet(
    ctx: &TaskContext,
    archive: &mut CaptureArchive,
    input: AcquiredPacket,
) -> Result<PacketData, Failure> {
    use crate::cc_077::Stage;
    use std::{
        io::{BufWriter, Write},
        sync::atomic::Ordering,
    };
    const INVALID: Failure = Failure::Invalid("CC-65");
    const LOST: Failure = Failure::Unavailable("CC-65");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-65"))
        } else {
            Ok(())
        }
    };
    check()?;
    let writer = archive.writer.as_ref().ok_or(INVALID)?;
    let packet = input.packet;
    let id = packet.stream;
    let track = writer
        .tracks
        .iter()
        .find(|t| t.index == id)
        .ok_or(INVALID)?;
    let rate = packet.pts.rate;
    if packet.pts.ticks == i64::MIN
        || writer.broken
        || input.take_id != writer.id
        || track.units != [rate.numerator.get(), rate.denominator.get()]
        || input.project_time.ticks < 0
    {
        return Err(INVALID);
    }
    let project = input.project_time;
    let ns = u64::try_from(
        (project.ticks as i128 * project.rate.denominator.get() as i128 * 1_000_000_000)
            / project.rate.numerator.get() as i128,
    )
    .map_err(|_| INVALID)?;
    let end = packet
        .pts
        .ticks
        .checked_add_unsigned(input.duration_ticks)
        .ok_or(INVALID)?;
    let duration_ns =
        (u128::from(input.duration_ticks) * u128::from(rate.denominator.get()) * 1_000_000_000)
            .div_ceil(u128::from(rate.numerator.get()));
    if duration_ns > u128::from(u64::MAX - ns) {
        return Err(INVALID);
    }

    let prev = writer.cursors.get(&id);
    let event = matches!(packet.media, PacketData::Geometry(_));
    let pts = packet.pts.ticks;
    let mut missing_ticks = 0;
    let mut missing_packets = input.sequence;
    if let Some(last) = prev {
        if ns < last.at {
            return Err(INVALID);
        }
        if last.clock != input.clock_id && !input.discontinuity {
            return Err(INVALID);
        }
        if input.sequence > last.sequence {
            missing_packets = input.sequence - last.sequence - 1;
        } else if !input.discontinuity || last.clock == input.clock_id {
            return Err(INVALID);
        }
        if !input.discontinuity {
            if pts < last.pts || (!event && last.end.is_some_and(|v| pts < v)) {
                return Err(INVALID);
            }
            if !event
                && !matches!(track.source, Source::Pointer)
                && let Some(stop) = last.end
            {
                missing_ticks = pts.abs_diff(stop);
            }
        }
    }
    let media_end = if event {
        prev.filter(|_| !input.discontinuity).and_then(|c| c.end)
    } else {
        Some(end)
    };
    let original = prev.map_or(&track.source, |p| &p.source);
    let replacement = match input.replacement {
        Some(d) if input.discontinuity => {
            let (source, name) = match d {
                DeviceChoice::Display(s) => (Source::Display(s.clone()), s),
                DeviceChoice::Window(s) => (Source::Window(s.clone()), s),
                DeviceChoice::Microphone(s) => (Source::Microphone(s.clone()), s),
                DeviceChoice::SystemAudio(s) => (Source::SystemAudio(s.clone()), s),
                DeviceChoice::Camera(s) => (Source::Camera(s.clone()), s),
            };
            if name.trim().is_empty()
                || std::mem::discriminant(original) != std::mem::discriminant(&source)
            {
                return Err(INVALID);
            }
            Some(source)
        }
        Some(_) => return Err(INVALID),
        None => None,
    };
    let source = replacement.as_ref().unwrap_or(original).clone();
    let previous = prev.and_then(|p| p.geometry);
    let geometry = input.geometry.or(previous);
    if input.discontinuity
        && !matches!(source, Source::Microphone(_) | Source::SystemAudio(_))
        && input.geometry.is_none()
    {
        return Err(INVALID);
    }
    if let Some(g) = geometry {
        let [x, y, w, h] = g.crop;
        if !g.scale.is_finite()
            || g.scale <= 0.
            || w == 0
            || h == 0
            || x.checked_add(w).is_none_or(|v| v > g.native[0])
            || y.checked_add(h).is_none_or(|v| v > g.native[1])
            || !matches!(g.rotation, 0 | 90 | 180 | 270)
            || matches!(source, Source::Microphone(_) | Source::SystemAudio(_))
        {
            return Err(INVALID);
        }
    }
    let video = matches!(
        source,
        Source::Display(_) | Source::Window(_) | Source::Camera(_)
    );
    let (kind, data): (SampleKind, &[u8]) = match &packet.media {
        PacketData::Image(frame) if video && input.duration_ticks > 0 => {
            let g = geometry.ok_or(INVALID)?;
            let row = usize::try_from(g.native[0])
                .ok()
                .and_then(|n| n.checked_mul(4))
                .ok_or(INVALID)?;
            if frame.pts != packet.pts
                || frame.size != g.native
                || frame.stride < row
                || frame.stride.checked_mul(g.native[1] as usize) != Some(frame.pixels.len())
                || !matches!(frame.format.as_str(), "rgba8" | "bgra8")
                || frame.color_space.trim().is_empty()
            {
                return Err(INVALID);
            }
            (
                SampleKind::Picture {
                    format: frame.format.clone(),
                    color: frame.color_space.clone(),
                    stride: frame.stride as u64,
                },
                &frame.pixels,
            )
        }
        PacketData::Sound(a)
            if matches!(source, Source::Microphone(_) | Source::SystemAudio(_))
                && input.duration_ticks > 0 =>
        {
            let channels = usize::from(a.channels);
            if a.pts != packet.pts
                || channels == 0
                || a.samples.is_empty()
                || !a.samples.len().is_multiple_of(channels)
                || a.samples.iter().any(|s| !s.is_finite())
            {
                return Err(INVALID);
            }
            let samples = (a.samples.len() / channels) as u128 * u128::from(rate.numerator.get());
            let units = u128::from(a.sample_rate.get()) * u128::from(rate.denominator.get());
            // A device timestamp may have a coarser time base than PCM.
            if (u128::from(input.duration_ticks) * units).abs_diff(samples) >= units
                || cfg!(target_endian = "big")
            {
                return Err(INVALID);
            }
            (
                SampleKind::Audio {
                    rate: a.sample_rate.get(),
                    channels: a.channels,
                },
                bytemuck::cast_slice(&a.samples),
            )
        }
        PacketData::Geometry(bounds)
            if (video || matches!(source, Source::Pointer)) && input.duration_ticks == 0 =>
        {
            let g = input.geometry.ok_or(INVALID)?;
            if bounds.origin.x != g.origin[0] as f32
                || bounds.origin.y != g.origin[1] as f32
                || bounds.width != g.native[0] as f32
                || bounds.height != g.native[1] as f32
            {
                return Err(INVALID);
            }
            (SampleKind::Geometry, &[])
        }
        PacketData::Pointer(p) if matches!(source, Source::Pointer) && geometry.is_some() => {
            if p.at != packet.pts
                || p.shape.trim().is_empty()
                || p.scale <= 0.
                || ![p.tip.x, p.tip.y, p.hotspot.x, p.hotspot.y, p.scale]
                    .into_iter()
                    .all(f32::is_finite)
            {
                return Err(INVALID);
            }
            (
                SampleKind::Pointer {
                    tip: [p.tip.x, p.tip.y],
                    hotspot: [p.hotspot.x, p.hotspot.y],
                    shape: p.shape.clone(),
                    scale: p.scale,
                    click: p.click,
                },
                &[],
            )
        }
        _ => return Err(INVALID),
    };
    if data.len() as u64 > writer.max_packet {
        return Err(LOST);
    }
    let changed = geometry != previous || matches!(kind, SampleKind::Geometry);
    let change = (changed || missing_ticks != 0 || missing_packets != 0 || input.discontinuity)
        .then_some(Change {
            stream: id,
            sequence: input.sequence,
            at_ns: ns,
            missing_packets,
            missing_ticks,
            reset: input.discontinuity,
            clock_id: input.clock_id,
            source: replacement,
            geometry: if changed { geometry } else { None },
        });
    let mut record = PacketRecord {
        stream: id,
        clock_id: input.clock_id,
        sequence: input.sequence,
        pts: packet.pts.ticks,
        duration_ticks: input.duration_ticks,
        project_ns: ns,
        discontinuity: input.discontinuity || missing_packets > 0 || missing_ticks > 0,
        geometry,
        change,
        kind,
        offset: 0,
        bytes: data.len() as u64,
        crc32: 0,
        blocks: Vec::new(),
        decoded_bytes: data.len() as u64,
    };
    // CC-77.01. Every raw frame is a keyframe. Keep interleaved late
    // packets on their own clocks instead of imposing a global PTS order.
    let rotate = writer
        .stage
        .as_ref()
        .is_some_and(|s| ns.saturating_sub(s.start) >= 2_000_000_000);
    if rotate || writer.pending.as_ref().is_some_and(|j| j.is_finished()) {
        recover_take_fragments(
            ctx,
            archive,
            if rotate {
                JournalAction::Rotate
            } else {
                JournalAction::Poll
            },
        )?;
    }
    let writer = archive.writer.as_mut().ok_or(INVALID)?;
    if writer.stage.is_none() {
        let temp = tempfile::Builder::new()
            .prefix(".capture-")
            .tempfile_in(&writer.directory)
            .map_err(|_| LOST)?;
        writer.stage = Some(Stage {
            file: BufWriter::with_capacity(128 * 1024, temp),
            start: ns,
            bytes: 0,
            records: Vec::new(),
        });
    }
    let stage = writer.stage.as_mut().ok_or(LOST)?;
    // CC-77.04. Bound physical writes by the granted storage. Recheck
    // at most every 16 MiB or half second. Leave the reserve untouched.
    if writer.check_after <= record.bytes || writer.checked.elapsed() >= Duration::from_millis(500)
    {
        let available = fs4::available_space(&writer.directory)
            .map_err(|_| LOST)?
            .saturating_sub(stage.file.buffer().len() as u64);
        writer.check_after = available.min((16 << 20) + record.bytes);
        writer.checked = std::time::Instant::now();
        archive.low_space = available.saturating_sub(record.bytes) < writer.reserve_bytes;
        if available < record.bytes || available == 0 {
            return Err(LOST);
        }
    }
    stage.records.try_reserve(1).map_err(|_| LOST)?;
    record.offset = stage.bytes;
    // CC-65.02 / CC-77.01. Independent lossless blocks avoid a second
    // frame allocation and inter-frame dependencies. When pixels do not
    // compress, store the input block directly without expansion.
    use lz4_flex::block::{compress_into, get_maximum_output_size};
    use rayon::prelude::*;
    const BLOCK: usize = 256 * 1024;
    const CAP: usize = get_maximum_output_size(BLOCK);
    let compress = matches!(record.kind, SampleKind::Picture { .. }) && data.len() >= 4096;
    let parallel = writer
        .pool
        .as_ref()
        .filter(|_| compress && data.len() >= 4 * 1024 * 1024);
    let width = parallel.map_or(1, |pool| 4 * pool.current_num_threads());
    let scratch = &mut writer.scratch;
    if compress {
        record
            .blocks
            .try_reserve_exact(data.len().div_ceil(BLOCK))
            .map_err(|_| LOST)?;
        scratch.resize(width * CAP, 0);
    }
    record.bytes = 0;
    let mut sum = crc32fast::Hasher::new();
    check()?;
    writer.broken = true;
    let mut incompressible = false;
    for part in data.chunks(width * BLOCK) {
        check()?;
        if !compress || incompressible {
            if compress {
                record
                    .blocks
                    .extend(part.chunks(BLOCK).map(|c| c.len() as u32));
            }
            sum.update(part);
            stage.file.write_all(part).map_err(|_| LOST)?;
            record.bytes += part.len() as u64;
            continue;
        }
        let count = part.len().div_ceil(BLOCK);
        let mut sizes = [0usize; 16];
        if let Some(pool) = parallel {
            pool.install(|| {
                part.par_chunks(BLOCK)
                    .zip(scratch.par_chunks_mut(CAP))
                    .zip(sizes.par_iter_mut())
                    .try_for_each(|((raw, slot), size)| {
                        *size = compress_into(raw, slot).map_err(|_| LOST)?;
                        Ok::<_, Failure>(())
                    })
            })?;
        } else {
            sizes[0] = compress_into(part, scratch).map_err(|_| LOST)?;
        }
        let before = record.bytes;
        for ((chunk, slot), &n) in part
            .chunks(BLOCK)
            .zip(scratch.chunks(CAP))
            .zip(&sizes[..count])
        {
            let stored = if n < chunk.len() { &slot[..n] } else { chunk };
            record.blocks.push(stored.len() as u32);
            sum.update(stored);
            stage.file.write_all(stored).map_err(|_| LOST)?;
            record.bytes += stored.len() as u64;
        }
        // No expansion and no further compression attempts on this
        // picture if a whole batch of blocks proved incompressible.
        incompressible = record.bytes - before == part.len() as u64;
    }
    check()?;
    record.crc32 = sum.finalize();
    writer.check_after = writer.check_after.saturating_sub(record.bytes);
    stage.bytes = stage.bytes.checked_add(record.bytes).ok_or(LOST)?;
    stage.records.push(record);
    writer.cursors.insert(
        id,
        Cursor {
            clock: input.clock_id,
            sequence: input.sequence,
            end: media_end,
            pts,
            at: ns,
            geometry,
            source,
        },
    );
    writer.broken = false;
    // CC-65.02. Only now can the adapter recycle the very same surface.
    // No outstanding compression task or seal reader refers to it.
    Ok(packet.media)
}
