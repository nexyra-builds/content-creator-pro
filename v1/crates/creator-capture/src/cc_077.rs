//! CC-77 · Journal independently recoverable recording fragments
//! Assignment: planning/tickets/CC-77.md
//! Prerequisites: CC-32, CC-65, CC-66

use creator_contracts::{Failure, TaskContext, domain::*};

use crate::cc_065::{Change, Cursor, PacketRecord, SampleKind, Source, Track};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io::BufWriter, thread::JoinHandle};
use tempfile::NamedTempFile;

/// CC-77. Only Start creates a fresh, private take directory. Recover opens
/// it read-only. Index loads one verified fragment's packet directory.
pub enum JournalAction<'a> {
    Start {
        directory: &'a Path,
        take: TakeManifest,
        reserve_bytes: u64,
        /// CC-45 / CC-65. Only this worker's granted slots and working
        /// memory are available. Source buffers belong to that reservation.
        budget: ResourceBudget,
    },
    #[doc(hidden)]
    Rotate,
    #[doc(hidden)]
    Poll,
    Finish {
        composed: Option<FileRecord>,
    },
    Recover {
        directory: &'a Path,
    },
    Index(usize),
    /// Read a single indexed packet into the caller's preallocated buffer.
    /// Capacity is a hard ceiling. No allocation based on unknown media.
    Read {
        packet: usize,
        buffer: &'a mut Vec<u8>,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StreamRange {
    pub stream: u32,
    pub clock_id: u64,
    pub first_sequence: u64,
    pub last_sequence: u64,
    pub start_pts: i64,
    pub end_pts: i64,
    pub start_ns: u64,
    pub end_ns: u64,
    pub first_duration_ns: u64,
    pub last_duration_ns: u64,
    pub discontinuity: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fragment {
    pub order: u64,
    pub bytes: u64,
    pub digest: Digest,
    pub index_digest: Digest,
    pub ranges: Vec<StreamRange>,
    pub changes: Vec<Change>,
}

/// CC-65 / CC-77. Keep summaries in memory, never a whole take's samples.
/// Keep the intersection of intact ranges separate from raw per-track
/// footage. Never bridge a device outage with another track's samples.
#[derive(Default)]
pub struct CaptureArchive {
    pub take: Option<TakeManifest>,
    pub composed: Option<FileRecord>,
    pub fragments: Vec<Fragment>,
    pub index: Vec<PacketRecord>,
    pub indexed_fragment: Option<usize>,
    pub recovered_orphans: Vec<u64>,
    pub missing_tail: bool,
    pub low_space: bool,
    pub incomplete_streams: Vec<u32>,
    pub synchronized_ranges_ns: Vec<[u64; 2]>,
    pub(crate) writer: Option<Writer>,
    verified: Vec<std::fs::Metadata>,
}

pub(crate) struct Stage {
    pub file: BufWriter<NamedTempFile>,
    pub start: u64,
    pub bytes: u64,
    pub records: Vec<PacketRecord>,
}
pub(crate) struct Writer {
    pub directory: PathBuf,
    pub id: String,
    pub tracks: Vec<Track>,
    pub cursors: BTreeMap<u32, Cursor>,
    pub stage: Option<Stage>,
    pub pending: Option<JoinHandle<Result<Fragment, Failure>>>,
    pub broken: bool,
    pub check_after: u64,
    pub checked: std::time::Instant,
    pub reserve_bytes: u64,
    pub scratch: Vec<u8>,
    pub pool: Option<rayon::ThreadPool>,
    pub parallel_seal: bool,
    pub max_packet: u64,
    reserve: Option<std::fs::File>,
    header: Digest,
}

#[derive(Serialize, Deserialize)]
struct Header {
    version: u32,
    id: String,
    tracks: Vec<Track>,
}

#[derive(Serialize, Deserialize)]
struct Directory {
    header: Digest,
    order: u64,
    previous: Digest,
    packets: Vec<PacketRecord>,
}
#[derive(Serialize, Deserialize)]
struct End {
    count: u64,
    last: Digest,
    composed: Option<(String, u64, Digest)>,
}

/// CC-77 · Journal independently recoverable recording fragments
///
/// Keep validated media and a continuous index during the take so a failed finalization does not lose the recording.
///
/// After a crash or a full volume, the editor can reopen the verified portion and report any missing tail.
///
/// # Implementation checklist
/// - [ ] `CC-77.01` Start video fragments on keyframes with a two-second initial target.
/// - [ ] `CC-77.02` Record each stream range and discontinuity.
/// - [ ] `CC-77.03` Stage, flush, validate and rename before journal publication.
/// - [ ] `CC-77.04` Reserve finalization space and warn before storage exhaustion.
/// - [ ] `CC-77.05` Scan orphaned fragments on restart and verify before recovery.
/// - [ ] `CC-77.06` Report missing tail and incomplete stream ranges honestly.
/// - [ ] `CC-77.07` Support long takes without a fixed duration quota.
///
/// # Required behavior and failure handling
/// Kill the recorder before and after rename, corrupt the final fragment and fill a disposable volume. Verify only intact synchronized portions reopen and missing time is reported.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
/// CC-77.01–07. Start and Finish run on the recorder worker. CC-65 rotates
/// on the next packet (all video is intra). A single independent verifier can overlap the
/// next fragment. A second rollover applies backpressure on the writer only.
/// The durable, append-only journal consists of the take header, one entry
/// per verified fragment and a final receipt binding the full digest chain.
pub fn recover_take_fragments(
    ctx: &TaskContext,
    archive: &mut CaptureArchive,
    mut action: JournalAction<'_>,
) -> Result<(), Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{
        fs::{self, File},
        io::{BufReader, Read, Seek, SeekFrom, Write},
        sync::atomic::Ordering,
    };
    const BAD: Failure = Failure::Invalid("CC-77");
    const IO: Failure = Failure::Unavailable("CC-77");
    const MAGIC: &[u8; 8] = b"NXTAKE01";
    const TAIL: u64 = 48;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-77"))
        } else {
            Ok(())
        }
    };
    if let Err(e) = check() {
        if let JournalAction::Read { buffer, .. } = &mut action {
            buffer.clear();
        }
        return Err(e);
    }
    // Journal metadata is length-bounded on read. No recovered document is
    // ever interpreted as a path grant for media outside this directory.
    let regular = |path: &Path| -> Result<File, Failure> {
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err(BAD);
        }
        let f = File::open(path).map_err(|_| IO)?;
        if !f.metadata().map_err(|_| IO)?.is_file() {
            return Err(BAD);
        }
        Ok(f)
    };
    let read_metadata = move |path: &Path| -> Result<Vec<u8>, Failure> {
        let mut file = regular(path)?;
        let len = file.metadata().map_err(|_| IO)?.len();
        if !(32..=64 * 1024 * 1024).contains(&len) {
            return Err(BAD);
        }
        let mut bytes = vec![0; len as usize];
        file.read_exact(&mut bytes).map_err(|_| IO)?;
        let offset = bytes.len() - 32;
        if Sha256::digest(&bytes[..offset])[..] != bytes[offset..] {
            return Err(BAD);
        }
        bytes.truncate(offset);
        Ok(bytes)
    };
    let sync = |dir: &Path| -> Result<(), Failure> {
        #[cfg(unix)]
        File::open(dir).and_then(|f| f.sync_all()).map_err(|_| IO)?;
        #[cfg(not(unix))]
        let _ = dir;
        Ok(())
    };
    let publish = move |dir: &Path, name: &str, bytes: &[u8]| -> Result<(), Failure> {
        if bytes.len() > 64 * 1024 * 1024 - 32 {
            return Err(BAD);
        }
        let mut temp = NamedTempFile::new_in(dir).map_err(|_| IO)?;
        temp.write_all(bytes)
            .and_then(|_| temp.write_all(&Sha256::digest(bytes)))
            .and_then(|_| temp.as_file().sync_all())
            .map_err(|_| IO)?;
        if read_metadata(temp.path())? != bytes {
            return Err(BAD);
        }
        temp.persist_noclobber(dir.join(name)).map_err(|_| IO)?;
        sync(dir)
    };
    let verify_composed = |file: &FileRecord, dir: &Path| -> Result<(), Failure> {
        if file.path.parent() != Some(dir)
            || file.bytes == 0
            || file
                .path
                .file_name()
                .and_then(|s| s.to_str())
                .is_none_or(|s| {
                    s == "complete"
                        || s == "take.json.sha"
                        || s.ends_with(".entry")
                        || s.ends_with(".nxp")
                        || s.starts_with(".capture-")
                })
        {
            return Err(BAD);
        }
        let mut input = regular(&file.path)?;
        if input.metadata().map_err(|_| IO)?.len() != file.bytes {
            return Err(BAD);
        }
        let mut sum = Sha256::new();
        let mut buf = vec![0; 256 * 1024];
        let mut left = file.bytes;
        while left != 0 {
            check()?;
            let n = left.min(buf.len() as u64) as usize;
            input.read_exact(&mut buf[..n]).map_err(|_| IO)?;
            sum.update(&buf[..n]);
            left -= n as u64;
        }
        if sum.finalize()[..] != file.sha256 {
            return Err(BAD);
        }
        Ok(())
    };
    // CC-77.02 / .06. Allow clock quantization only for adjacent
    // native samples. A whole missing packet is always a real gap,
    // including when the next packet starts a different fragment.
    let tolerance = |duration: u64, units: [u32; 2]| {
        let tick = (u64::from(units[1]) * 1_000_000_000).div_ceil(u64::from(units[0]));
        duration.saturating_sub(1).min(tick)
    };
    // CC-77.02–05. The footer binds the exact packet directory to this
    // take and predecessor. Verify all offsets and payload CRCs in a single
    // sequential pass while computing the file's SHA-256 for the journal.
    let inspect = move |mut file: File,
                        header: Digest,
                        order: u64,
                        previous: Digest,
                        tracks: &[Track],
                        cached: Option<&Fragment>,
                        cancelled: &dyn Fn() -> Result<(), Failure>|
          -> Result<(Fragment, Vec<PacketRecord>), Failure> {
        let bytes = file.metadata().map_err(|_| IO)?.len();
        if bytes < TAIL {
            return Err(BAD);
        }
        file.seek(SeekFrom::End(-(TAIL as i64))).map_err(|_| IO)?;
        let mut tail = [0u8; TAIL as usize];
        file.read_exact(&mut tail).map_err(|_| IO)?;
        if &tail[40..] != MAGIC {
            return Err(BAD);
        }
        let len = u64::from_le_bytes(tail[..8].try_into().map_err(|_| BAD)?);
        if len > bytes - TAIL || len > 64 * 1024 * 1024 {
            return Err(BAD);
        }
        let payload = bytes - TAIL - len;
        file.seek(SeekFrom::Start(payload)).map_err(|_| IO)?;
        let mut index = vec![0; len as usize];
        file.read_exact(&mut index).map_err(|_| IO)?;
        let index_digest: Digest = Sha256::digest(&index).into();
        if index_digest[..] != tail[8..40] {
            return Err(BAD);
        }
        let dir: Directory = serde_json::from_slice(&index).map_err(|_| BAD)?;
        if dir.header != header
            || dir.order != order
            || dir.previous != previous
            || dir.packets.is_empty()
        {
            return Err(BAD);
        }
        if let Some(verified) = cached {
            if bytes != verified.bytes || index_digest != verified.index_digest {
                return Err(BAD);
            }
            return Ok((verified.clone(), dir.packets));
        }
        file.rewind().map_err(|_| IO)?;
        let mut input = BufReader::with_capacity(128 * 1024, file);
        let mut sum = Sha256::new();
        let mut offset = 0u64;
        let mut buf = vec![0; 256 * 1024];
        let mut ranges = Vec::<StreamRange>::new();
        let mut changes = Vec::new();
        let mut latest = BTreeMap::<u32, usize>::new();
        for r in &dir.packets {
            cancelled()?;
            let t = tracks.iter().find(|t| t.index == r.stream).ok_or(BAD)?;
            if r.offset != offset || r.bytes > payload - offset || t.units.contains(&0) {
                return Err(BAD);
            }
            // CC-65.06 / CC-77.05. Recheck packet layout before publishing
            // an orphan. A self-consistent checksum is insufficient by itself.
            if r.pts == i64::MIN
                || r.geometry.is_some_and(|g| {
                    let [x, y, w, h] = g.crop;
                    w == 0
                        || h == 0
                        || x.checked_add(w).is_none_or(|v| v > g.native[0])
                        || y.checked_add(h).is_none_or(|v| v > g.native[1])
                        || !g.scale.is_finite()
                        || g.scale <= 0.
                        || !matches!(g.rotation, 0 | 90 | 180 | 270)
                })
            {
                return Err(BAD);
            }
            let visual = matches!(
                t.source,
                Source::Display(_) | Source::Window(_) | Source::Camera(_)
            );
            match &r.kind {
                SampleKind::Picture {
                    stride,
                    format,
                    color,
                } if visual => {
                    let g = r.geometry.ok_or(BAD)?;
                    if r.duration_ticks == 0
                        || *stride < u64::from(g.native[0]) * 4
                        || stride.checked_mul(g.native[1] as u64) != Some(r.decoded_bytes)
                        || !matches!(format.as_str(), "rgba8" | "bgra8")
                        || color.trim().is_empty()
                    {
                        return Err(BAD);
                    }
                }
                SampleKind::Audio { rate, channels }
                    if matches!(t.source, Source::SystemAudio(_) | Source::Microphone(_)) =>
                {
                    let step = 4 * u64::from(*channels);
                    if step == 0
                        || *rate == 0
                        || r.duration_ticks == 0
                        || r.geometry.is_some()
                        || r.decoded_bytes == 0
                        || !r.decoded_bytes.is_multiple_of(step)
                    {
                        return Err(BAD);
                    }
                    let tick = u128::from(*rate) * u128::from(t.units[1]);
                    if (u128::from(r.duration_ticks) * tick)
                        .abs_diff(u128::from(r.decoded_bytes / step) * u128::from(t.units[0]))
                        >= tick
                    {
                        return Err(BAD);
                    }
                }
                SampleKind::Geometry
                    if (visual || matches!(t.source, Source::Pointer))
                        && r.duration_ticks == 0
                        && r.decoded_bytes == 0
                        && r.geometry.is_some() => {}
                SampleKind::Pointer { scale, shape, .. }
                    if matches!(t.source, Source::Pointer)
                        && *scale > 0.
                        && !shape.trim().is_empty()
                        && r.decoded_bytes == 0
                        && r.geometry.is_some() => {}
                _ => return Err(BAD),
            }
            if r.blocks.is_empty() {
                if r.bytes != r.decoded_bytes {
                    return Err(BAD);
                }
            } else {
                if !matches!(r.kind, SampleKind::Picture { .. })
                    || r.decoded_bytes.div_ceil(256 * 1024) != r.blocks.len() as u64
                {
                    return Err(BAD);
                }
                let mut raw = r.decoded_bytes;
                let mut size = 0u64;
                for &n in &r.blocks {
                    if n == 0 || u64::from(n) > raw.min(256 * 1024) {
                        return Err(BAD);
                    }
                    raw = raw.saturating_sub(256 * 1024);
                    size += u64::from(n);
                }
                if size != r.bytes {
                    return Err(BAD);
                }
            }
            let end_pts = r.pts.checked_add_unsigned(r.duration_ticks).ok_or(BAD)?;
            let d = (u128::from(r.duration_ticks) * u128::from(t.units[1]) * 1_000_000_000)
                .div_ceil(u128::from(t.units[0]));
            let end_ns = r
                .project_ns
                .checked_add(u64::try_from(d).map_err(|_| BAD)?)
                .ok_or(BAD)?;
            let mut crc = crc32fast::Hasher::new();
            let mut left = r.bytes;
            while left != 0 {
                cancelled()?;
                let n = left.min(buf.len() as u64) as usize;
                input.read_exact(&mut buf[..n]).map_err(|_| IO)?;
                crc.update(&buf[..n]);
                sum.update(&buf[..n]);
                left -= n as u64;
            }
            if crc.finalize() != r.crc32 {
                return Err(BAD);
            }
            offset += r.bytes;
            if let Some(c) = &r.change {
                changes.push(c.clone());
            }
            if matches!(r.kind, SampleKind::Geometry) {
                if r.discontinuity {
                    latest.remove(&r.stream);
                }
                continue;
            }
            let previous_range = latest.get(&r.stream).copied();
            let time_gap = previous_range.is_some_and(|i| {
                let last = &ranges[i];
                // Keep contiguous native samples together when the fitted
                // device rate moves the next boundary by a fractional tick.
                r.project_ns.saturating_sub(last.end_ns) > tolerance(last.last_duration_ns, t.units)
            });
            if !r.discontinuity
                && !time_gap
                && let Some(i) = previous_range
            {
                let range = &mut ranges[i];
                if range.clock_id != r.clock_id
                    || r.sequence <= range.last_sequence
                    || r.pts < range.end_pts
                {
                    return Err(BAD);
                }
                range.last_sequence = r.sequence;
                range.end_pts = end_pts;
                range.end_ns = range.end_ns.max(end_ns);
                range.last_duration_ns = d as u64;
            } else {
                latest.insert(r.stream, ranges.len());
                ranges.push(StreamRange {
                    stream: r.stream,
                    clock_id: r.clock_id,
                    first_sequence: r.sequence,
                    last_sequence: r.sequence,
                    start_pts: r.pts,
                    end_pts,
                    start_ns: r.project_ns,
                    end_ns,
                    first_duration_ns: d as u64,
                    last_duration_ns: d as u64,
                    discontinuity: r.discontinuity || time_gap,
                });
            }
        }
        if offset != payload {
            return Err(BAD);
        }
        sum.update(index);
        sum.update(tail);
        let digest = sum.finalize().into();
        Ok((
            Fragment {
                order,
                bytes,
                digest,
                index_digest,
                ranges,
                changes,
            },
            dir.packets,
        ))
    };
    let append = |a: &mut CaptureArchive, dir: &Path, f: Fragment| -> Result<(), Failure> {
        if f.order != a.fragments.len() as u64 {
            return Err(BAD);
        }
        let path = dir.join(format!("{:016x}.nxp", f.order));
        let stat = path.symlink_metadata().map_err(|_| IO)?;
        if !stat.is_file() || stat.len() != f.bytes {
            return Err(BAD);
        }
        a.verified.push(stat);
        a.take.as_mut().ok_or(BAD)?.fragments.push(FileRecord {
            path,
            sha256: f.digest,
            bytes: f.bytes,
        });
        a.fragments.push(f);
        Ok(())
    };
    let summarize = |a: &mut CaptureArchive| -> Result<(), Failure> {
        // CC-77.06. Intersect sorted spans, never just the outer endpoints.
        // Sparse pointer events do not gate continuous picture or sound.
        let mut common = vec![[0, u64::MAX]];
        let tracks = &a.take.as_ref().ok_or(BAD)?.streams;
        let required = |id| tracks.iter().any(|t| t.index == id && t.device.is_some());
        let mut beginning = u64::MAX;
        let mut ending = 0;
        for r in a
            .fragments
            .iter()
            .flat_map(|f| &f.ranges)
            .filter(|r| required(r.stream))
        {
            beginning = beginning.min(r.start_ns);
            ending = ending.max(r.end_ns);
        }
        a.incomplete_streams.clear();
        for t in tracks.iter().filter(|t| t.device.is_some()) {
            let mut intervals: Vec<[u64; 2]> = Vec::new();
            let mut gap = false;
            let units = [t.time_base.numerator.get(), t.time_base.denominator.get()];
            let mut last_duration = 0;
            for r in a
                .fragments
                .iter()
                .flat_map(|f| &f.ranges)
                .filter(|r| r.stream == t.index)
            {
                if intervals.is_empty() {
                    gap |= r.start_ns.saturating_sub(beginning) >= r.first_duration_ns;
                }
                let slack = if r.discontinuity {
                    0
                } else {
                    tolerance(last_duration, units)
                };
                last_duration = r.last_duration_ns;
                gap |= r.discontinuity;
                if let Some(prev) = intervals.last_mut() {
                    if r.start_ns.saturating_sub(prev[1]) <= slack {
                        prev[1] = prev[1].max(r.end_ns);
                        continue;
                    }
                    gap = true;
                }
                intervals.push([r.start_ns, r.end_ns]);
            }
            if gap
                || intervals
                    .last()
                    .is_none_or(|r| ending.saturating_sub(r[1]) >= last_duration)
                || a.fragments.iter().any(|f| {
                    f.changes.iter().any(|c| {
                        c.stream == t.index
                            && (c.reset || c.missing_packets != 0 || c.missing_ticks != 0)
                    })
                })
            {
                a.incomplete_streams.push(t.index);
            }
            let mut joined = Vec::new();
            let (mut left, mut right) = (0, 0);
            while left < common.len() && right < intervals.len() {
                let (x, y) = (common[left], intervals[right]);
                let lo = x[0].max(y[0]);
                let hi = x[1].min(y[1]);
                if lo < hi {
                    joined.push([lo, hi]);
                }
                if x[1] <= y[1] {
                    left += 1;
                } else {
                    right += 1;
                }
            }
            common = joined;
        }
        a.synchronized_ranges_ns = common;
        Ok(())
    };
    let snapshot = |stream: &StreamDescriptor| -> Result<Track, Failure> {
        let source = match &stream.device {
            Some(DeviceChoice::Display(s)) => Source::Display(s.clone()),
            Some(DeviceChoice::Window(s)) => Source::Window(s.clone()),
            Some(DeviceChoice::Microphone(s)) => Source::Microphone(s.clone()),
            Some(DeviceChoice::SystemAudio(s)) => Source::SystemAudio(s.clone()),
            Some(DeviceChoice::Camera(s)) => Source::Camera(s.clone()),
            None => Source::Pointer,
        };
        if stream.codec.trim().is_empty()
            || match &source {
                Source::Pointer => false,
                Source::Display(s)
                | Source::Window(s)
                | Source::Microphone(s)
                | Source::SystemAudio(s)
                | Source::Camera(s) => s.trim().is_empty(),
            }
        {
            return Err(BAD);
        }
        let bounds = stream
            .geometry
            .as_ref()
            .map(|g| [g.origin.x, g.origin.y, g.width, g.height]);
        if bounds.is_some_and(|v| !v.iter().all(|x| x.is_finite()) || v[2] <= 0. || v[3] <= 0.) {
            return Err(BAD);
        }
        Ok(Track {
            index: stream.index,
            source,
            codec: stream.codec.clone(),
            units: [
                stream.time_base.numerator.get(),
                stream.time_base.denominator.get(),
            ],
            bounds,
        })
    };

    match action {
        JournalAction::Start {
            directory,
            take,
            reserve_bytes,
            budget,
        } => {
            if archive.take.is_some()
                || archive.writer.is_some()
                || take.take_id.trim().is_empty()
                || !take.fragments.is_empty()
                || !take.clock_maps.is_empty()
                || reserve_bytes == 0
            {
                return Err(BAD);
            }
            // CC-65.02 / CC-77.01. Reserve the writer and optional
            // seal reader first. Only admitted spare workers can compress
            // independent picture blocks. Never expand the global pool.
            let slots = budget
                .threads
                .min(std::thread::available_parallelism().map_or(1, usize::from));
            let working = budget.ram_bytes.checked_sub(2 << 20).ok_or(IO)?;
            if slots == 0 || working < 512 * 1024 {
                return Err(IO);
            }
            let teams = slots
                .saturating_sub(2)
                .min(4)
                .min((working / (4 << 20)) as usize);
            let pool = if teams >= 2 {
                rayon::ThreadPoolBuilder::new()
                    .num_threads(teams)
                    .thread_name(|i| format!("take-encode-{i}"))
                    .build()
                    .ok()
            } else {
                None
            };
            let scratch = pool.as_ref().map_or(1, |p| 4 * p.current_num_threads())
                * lz4_flex::block::get_maximum_output_size(256 * 1024);
            let max_packet = working.checked_sub(scratch as u64).ok_or(IO)?;
            let tracks = take
                .streams
                .iter()
                .map(snapshot)
                .collect::<Result<Vec<_>, _>>()?;
            if !tracks
                .iter()
                .any(|t| matches!(t.source, Source::Display(_) | Source::Window(_)))
                || tracks
                    .iter()
                    .map(|t| t.index)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len()
                    != tracks.len()
            {
                return Err(BAD);
            }
            let info = Header {
                version: 1,
                id: take.take_id.clone(),
                tracks,
            };
            let header = serde_json::to_vec(&info).map_err(|_| BAD)?;
            let digest = Sha256::digest(&header).into();
            let builder = fs::DirBuilder::new();
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                let mut private = builder;
                private.mode(0o700).create(directory).map_err(|_| IO)?;
            }
            #[cfg(not(unix))]
            builder.create(directory).map_err(|_| IO)?;
            let setup = (|| {
                if fs4::available_space(directory).map_err(|_| IO)? <= reserve_bytes {
                    return Err(IO);
                }
                let reserve = tempfile::tempfile_in(directory).map_err(|_| IO)?;
                fs4::FileExt::allocate(&reserve, reserve_bytes).map_err(|_| IO)?;
                check()?;
                publish(directory, "take.json.sha", &header)?;
                Ok::<_, Failure>(reserve)
            })();
            if setup.is_err() {
                let _ = fs::remove_dir(directory);
            }
            let reserve = setup?;
            *archive = CaptureArchive {
                take: Some(take),
                missing_tail: true,
                writer: Some(Writer {
                    directory: directory.to_owned(),
                    id: info.id,
                    tracks: info.tracks,
                    cursors: BTreeMap::new(),
                    stage: None,
                    pending: None,
                    broken: false,
                    check_after: 0,
                    checked: std::time::Instant::now(),
                    reserve_bytes,
                    scratch: Vec::with_capacity(scratch),
                    pool,
                    parallel_seal: slots > 1,
                    max_packet,
                    reserve: Some(reserve),
                    header: digest,
                }),
                ..Default::default()
            };
        }
        JournalAction::Recover { directory } => {
            if archive.writer.is_some() || !directory.symlink_metadata().is_ok_and(|m| m.is_dir()) {
                return Err(BAD);
            }
            let meta = read_metadata(&directory.join("take.json.sha"))?;
            let header = Sha256::digest(&meta).into();
            let info: Header = serde_json::from_slice(&meta).map_err(|_| BAD)?;
            if info.version != 1
                || info.id.trim().is_empty()
                || !info
                    .tracks
                    .iter()
                    .any(|t| matches!(t.source, Source::Display(_) | Source::Window(_)))
            {
                return Err(BAD);
            }
            let mut streams = Vec::new();
            for t in &info.tracks {
                let device = match &t.source {
                    Source::Display(s) => Some(DeviceChoice::Display(s.clone())),
                    Source::Window(s) => Some(DeviceChoice::Window(s.clone())),
                    Source::Camera(s) => Some(DeviceChoice::Camera(s.clone())),
                    Source::Microphone(s) => Some(DeviceChoice::Microphone(s.clone())),
                    Source::SystemAudio(s) => Some(DeviceChoice::SystemAudio(s.clone())),
                    Source::Pointer => None,
                };
                let stream = StreamDescriptor {
                    index: t.index,
                    device,
                    codec: t.codec.clone(),
                    time_base: Rate {
                        numerator: NonZeroU32::new(t.units[0]).ok_or(BAD)?,
                        denominator: NonZeroU32::new(t.units[1]).ok_or(BAD)?,
                    },
                    geometry: t.bounds.map(|[x, y, width, height]| Rect {
                        origin: Point { x, y },
                        width,
                        height,
                    }),
                };
                if snapshot(&stream)? != *t
                    || streams
                        .iter()
                        .any(|v: &StreamDescriptor| v.index == stream.index)
                {
                    return Err(BAD);
                }
                streams.push(stream);
            }
            let mut recovered = CaptureArchive {
                take: Some(TakeManifest {
                    take_id: info.id,
                    streams,
                    fragments: vec![],
                    clock_maps: vec![],
                }),
                missing_tail: true,
                ..Default::default()
            };
            // A staged file has no durable name. Only contiguous, chained,
            // verified .nxp files can extend the prefix, including an orphan
            // whose rename completed before its journal entry reached disk.
            let mut previous = header;
            let mut n = 0u64;
            loop {
                check()?;
                let path = directory.join(format!("{n:016x}.nxp"));
                if !path.try_exists().map_err(|_| IO)? {
                    break;
                }
                let tested = regular(&path).and_then(|file| {
                    inspect(file, header, n, previous, &info.tracks, None, &check)
                });
                let fragment = match tested {
                    Ok((f, _)) => f,
                    Err(Failure::Cancelled(t)) => return Err(Failure::Cancelled(t)),
                    Err(_) => break,
                };
                let entry = directory.join(format!("{n:016x}.entry"));
                if entry.try_exists().map_err(|_| IO)? {
                    let expected = read_metadata(&entry)
                        .ok()
                        .and_then(|b| serde_json::from_slice::<Fragment>(&b).ok());
                    if expected.as_ref() != Some(&fragment) {
                        break;
                    }
                } else {
                    recovered.recovered_orphans.push(n);
                }
                previous = fragment.digest;
                append(&mut recovered, directory, fragment)?;
                n = n.checked_add(1).ok_or(BAD)?;
            }
            if let Ok(receipt) = read_metadata(&directory.join("complete"))
                && let Ok(end) = serde_json::from_slice::<End>(&receipt)
                && n != 0
                && n == end.count
                && end.last == previous
            {
                recovered.missing_tail = false;
                if let Some((name, bytes, sha256)) = end.composed {
                    let path = directory.join(name);
                    let f = FileRecord {
                        path,
                        sha256,
                        bytes,
                    };
                    if verify_composed(&f, directory).is_ok() {
                        recovered.composed = Some(f);
                    } else {
                        recovered.missing_tail = true;
                    }
                }
            }
            summarize(&mut recovered)?;
            check()?;
            *archive = recovered;
        }
        JournalAction::Index(i) => {
            archive.indexed_fragment = None;
            archive.index.clear();
            let take = archive.take.as_ref().ok_or(BAD)?;
            let f = take.fragments.get(i).ok_or(BAD)?;
            let base = f.path.parent().ok_or(BAD)?;
            let meta = read_metadata(&base.join("take.json.sha"))?;
            let header = Sha256::digest(&meta).into();
            let previous = if i == 0 {
                header
            } else {
                take.fragments[i - 1].sha256
            };
            let tracks = take
                .streams
                .iter()
                .map(snapshot)
                .collect::<Result<Vec<_>, _>>()?;
            let file = regular(&f.path)?;
            let stat = file.metadata().map_err(|_| IO)?;
            let prior = archive.verified.get(i).ok_or(BAD)?;
            let mut unchanged = stat.len() == prior.len()
                && stat.modified().is_ok()
                && stat.modified().ok() == prior.modified().ok();
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                unchanged &= (stat.dev(), stat.ino(), stat.ctime(), stat.ctime_nsec())
                    == (prior.dev(), prior.ino(), prior.ctime(), prior.ctime_nsec());
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                unchanged &= stat.creation_time() == prior.creation_time();
            }
            // CC-77.05. Full scan on recovery or identity change. An
            // unchanged fragment needs only its bound footer and index.
            // Reading a packet always checks the actual payload again.
            let cached = archive.fragments.get(i).filter(|_| unchanged);
            let (fragment, packets) =
                inspect(file, header, i as u64, previous, &tracks, cached, &check)?;
            if f.sha256 != fragment.digest || archive.fragments.get(i) != Some(&fragment) {
                return Err(BAD);
            }
            archive.indexed_fragment = Some(i);
            archive.index = packets;
        }
        JournalAction::Read { packet, buffer } => {
            let read = (|| -> Result<(), Failure> {
                let i = archive.indexed_fragment.ok_or(BAD)?;
                let f = archive
                    .take
                    .as_ref()
                    .and_then(|take| take.fragments.get(i))
                    .ok_or(BAD)?;
                let r = archive.index.get(packet).ok_or(BAD)?;
                let len = usize::try_from(r.decoded_bytes).map_err(|_| BAD)?;
                if buffer.capacity() < len {
                    return Err(IO);
                }
                let mut input = regular(&f.path)?;
                if input.metadata().map_err(|_| IO)?.len() != f.bytes {
                    return Err(BAD);
                }
                input.seek(SeekFrom::Start(r.offset)).map_err(|_| IO)?;
                // CC-77.05. Keep initialized pixels between reads. Every
                // successful path overwrites each byte and an error empties
                // the buffer. Coalesce small compressed blocks within this
                // packet only. Literal blocks bypass the read buffer.
                buffer.resize(len, 0);
                let capacity = if r.bytes < r.decoded_bytes {
                    r.bytes.min(128 * 1024) as usize
                } else {
                    0
                };
                let mut input = BufReader::with_capacity(capacity, input.take(r.bytes));
                let mut sum = crc32fast::Hasher::new();
                let mut compressed = Vec::new();
                for (j, chunk) in buffer.chunks_mut(256 * 1024).enumerate() {
                    check()?;
                    let size = if r.blocks.is_empty() {
                        chunk.len()
                    } else {
                        *r.blocks.get(j).ok_or(BAD)? as usize
                    };
                    if size == chunk.len() {
                        input.read_exact(chunk).map_err(|_| IO)?;
                        sum.update(chunk);
                    } else if size > 0 && size < chunk.len() {
                        compressed.resize(size, 0);
                        input.read_exact(&mut compressed).map_err(|_| IO)?;
                        sum.update(&compressed);
                        if lz4_flex::block::decompress_into(&compressed, chunk).map_err(|_| BAD)?
                            != chunk.len()
                        {
                            return Err(BAD);
                        }
                    } else {
                        return Err(BAD);
                    }
                }
                if input.get_ref().limit() != 0
                    || !input.buffer().is_empty()
                    || sum.finalize() != r.crc32
                {
                    return Err(BAD);
                }
                check()
            })();
            if read.is_err() {
                buffer.clear();
            }
            read?;
        }
        JournalAction::Rotate | JournalAction::Poll | JournalAction::Finish { .. } => {
            let mut writer = archive.writer.take().ok_or(BAD)?;
            if writer.broken {
                return Err(IO);
            }
            if let Some(job) = writer.pending.take() {
                if matches!(action, JournalAction::Poll) && !job.is_finished() {
                    writer.pending = Some(job);
                    archive.writer = Some(writer);
                    return Ok(());
                }
                let verified = job.join().map_err(|_| IO)??;
                append(archive, &writer.directory, verified)?;
            }
            check()?;
            if matches!(action, JournalAction::Poll) {
                archive.writer = Some(writer);
                return Ok(());
            }
            let finishing = matches!(action, JournalAction::Finish { .. });
            if finishing {
                drop(writer.reserve.take());
            }
            if let Some(stage) = writer.stage.take().filter(|s| !s.records.is_empty()) {
                let order = archive.fragments.len() as u64;
                let header = writer.header;
                let previous = archive.fragments.last().map_or(header, |f| f.digest);
                let directory = writer.directory.clone();
                let tracks = writer.tracks.clone();
                let seal = move || -> Result<Fragment, Failure> {
                    let mut file = stage.file.into_inner().map_err(|_| IO)?;
                    let meta = serde_json::to_vec(&Directory {
                        header,
                        order,
                        previous,
                        packets: stage.records,
                    })
                    .map_err(|_| BAD)?;
                    if meta.len() > 64 * 1024 * 1024 {
                        return Err(BAD);
                    }
                    file.write_all(&meta)
                        .and_then(|_| file.write_all(&(meta.len() as u64).to_le_bytes()))
                        .and_then(|_| file.write_all(&Sha256::digest(&meta)))
                        .and_then(|_| file.write_all(MAGIC))
                        .and_then(|_| file.flush())
                        .and_then(|_| file.as_file().sync_all())
                        .map_err(|_| IO)?;
                    drop(meta);
                    let (fragment, _) = inspect(
                        file.reopen().map_err(|_| IO)?,
                        header,
                        order,
                        previous,
                        &tracks,
                        None,
                        &|| Ok(()),
                    )?;
                    let name = directory.join(format!("{order:016x}.nxp"));
                    file.persist_noclobber(name).map_err(|_| IO)?;
                    sync(&directory)?;
                    publish(
                        &directory,
                        &format!("{order:016x}.entry"),
                        &serde_json::to_vec(&fragment).map_err(|_| BAD)?,
                    )?;
                    Ok(fragment)
                };
                if finishing || !writer.parallel_seal {
                    append(archive, &writer.directory, seal()?)?;
                } else {
                    writer.pending = Some(
                        std::thread::Builder::new()
                            .name("take-seal".into())
                            .spawn(seal)
                            .map_err(|_| IO)?,
                    );
                }
            }
            if let JournalAction::Finish { composed } = action {
                summarize(archive)?;
                let last = archive.fragments.last().ok_or(BAD)?.digest;
                let mut receipt = End {
                    count: archive.fragments.len() as u64,
                    last,
                    composed: None,
                };
                if let Some(f) = &composed {
                    verify_composed(f, &writer.directory)?;
                    let name = f.path.file_name().and_then(|n| n.to_str()).ok_or(BAD)?;
                    receipt.composed = Some((name.to_owned(), f.bytes, f.sha256));
                }
                check()?;
                if archive.synchronized_ranges_ns.is_empty() {
                    return Err(BAD);
                }
                publish(
                    &writer.directory,
                    "complete",
                    &serde_json::to_vec(&receipt).map_err(|_| BAD)?,
                )?;
                archive.composed = composed;
                archive.missing_tail = false;
            } else {
                archive.writer = Some(writer);
            }
        }
    }
    Ok(())
}
