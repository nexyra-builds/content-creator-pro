//! CC-84. Seek past media payloads. Limit reads to fixed-size headers inside
//! each enclosing box, independent of source length. No codecs or external
//! references are opened. This is a metadata probe, not a stream validator.
use creator_probe::MediaInfo;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub enum Failure {
    Access,
    Unsupported,
}

/// CC-84. Detect the format from the file, never from the extension.
pub fn inspect(path: &Path) -> Result<MediaInfo, Failure> {
    if !path.is_file() {
        return Err(Failure::Access);
    }
    let file = File::open(path).map_err(|_| Failure::Access)?;
    let meta = file.metadata().map_err(|_| Failure::Access)?;
    if !meta.is_file() {
        return Err(Failure::Access);
    }
    let mut input = Reader {
        file,
        remaining: 65_536,
    };
    let all = Span {
        start: 0,
        end: meta.len(),
    };
    let first = input.read::<12>(all, 0).ok_or(Failure::Unsupported)?;
    if &first[..4] == b"RIFF" && &first[8..] == b"WAVE" {
        input.wav(all, first)
    } else {
        input.movie(all)
    }
    .ok_or(Failure::Unsupported)
}

#[derive(Clone, Copy)]
struct Span {
    start: u64,
    end: u64,
}

struct Reader {
    file: File,
    // Header traversal budget for malformed files, not a byte or duration cap.
    remaining: usize,
}

impl Reader {
    /// CC-84. Bounds and work checks before seeking. Never allocate a file-supplied size.
    fn read<const N: usize>(&mut self, span: Span, offset: u64) -> Option<[u8; N]> {
        self.remaining = self.remaining.checked_sub(1)?;
        let pos = span.start.checked_add(offset)?;
        if pos.checked_add(N as u64)? > span.end {
            return None;
        }
        let mut bytes = [0; N];
        self.file.seek(SeekFrom::Start(pos)).ok()?;
        self.file.read_exact(&mut bytes).ok()?;
        Some(bytes)
    }

    /// CC-84. Read ISO box boundaries, including 64-bit spans and terminal mdat.
    fn boxes(
        &mut self,
        mut area: Span,
        mut visit: impl FnMut(&mut Self, [u8; 4], Span) -> Option<()>,
    ) -> Option<()> {
        while area.start < area.end {
            let raw = self.read::<8>(area, 0)?;
            let (header, len) = match u32::from_be_bytes(raw[..4].try_into().ok()?) {
                0 => (8, area.end - area.start),
                1 => (16, u64::from_be_bytes(self.read(area, 8)?)),
                n => (8, u64::from(n)),
            };
            let end = area.start.checked_add(len)?;
            if len < header || end > area.end {
                return None;
            }
            visit(
                self,
                raw[4..].try_into().ok()?,
                Span {
                    start: area.start + header,
                    end,
                },
            )?;
            area.start = end;
        }
        Some(())
    }

    /// CC-84. Read movie duration in movie timescale units. Prefer the largest
    /// declared video track. Reject fragmented inputs until fragment clocks are handled.
    fn movie(&mut self, all: Span) -> Option<MediaInfo> {
        let mut ms = None;
        let mut video = None;
        let mut audio = false;
        let mut payload = false;
        let mut brand = None;
        self.boxes(all, |r, tag, data| {
            match &tag {
                b"ftyp" => brand = Some(r.read::<4>(data, 0)?),
                b"mdat" => payload |= data.end > data.start,
                b"moof" => return None,
                b"moov" => r.boxes(data, |r, item, body| {
                    match &item {
                        b"mvhd" => {
                            let (scale, ticks) = match r.read::<1>(body, 0)?[0] {
                                0 => {
                                    let n = u32::from_be_bytes(r.read(body, 16)?);
                                    if n == u32::MAX {
                                        return None;
                                    }
                                    (u32::from_be_bytes(r.read(body, 12)?), u64::from(n))
                                }
                                1 => (
                                    u32::from_be_bytes(r.read(body, 20)?),
                                    u64::from_be_bytes(r.read(body, 24)?),
                                ),
                                _ => return None,
                            };
                            if ticks == u64::MAX || ms.is_some() {
                                return None;
                            }
                            ms = Some(milliseconds(ticks, scale)?);
                        }
                        b"trak" => r.track(body, &mut video, &mut audio)?,
                        b"mvex" => return None,
                        _ => {}
                    }
                    Some(())
                })?,
                _ => {}
            }
            Some(())
        })?;
        if !payload || (!audio && video.is_none()) {
            return None;
        }
        let format = match &brand? {
            b"qt  " => "MOV",
            b"M4A " if video.is_none() => "M4A",
            _ => "MP4",
        };
        let (width, height) = video.unwrap_or_default();
        Some(MediaInfo {
            duration_ms: ms?,
            width,
            height,
            format: format.into(),
        })
    }

    /// CC-84. Classify the actual handler and require a non-empty sample table.
    /// A zero-sized video is invalid, never a substitute for an audio-only file.
    fn track(
        &mut self,
        area: Span,
        video: &mut Option<(u32, u32)>,
        audio: &mut bool,
    ) -> Option<()> {
        let mut header = None;
        let mut handler = None;
        let mut samples = 0;
        self.boxes(area, |r, tag, body| {
            match &tag {
                b"tkhd" => header = Some(body),
                b"mdia" => r.boxes(body, |r, tag, data| {
                    match &tag {
                        b"hdlr" => handler = Some(r.read::<4>(data, 8)?),
                        b"minf" => r.boxes(data, |r, tag, table| {
                            if &tag == b"stbl" {
                                r.boxes(table, |r, tag, entry| {
                                    if matches!(&tag, b"stsz" | b"stz2") {
                                        samples = u32::from_be_bytes(r.read(entry, 8)?);
                                    }
                                    Some(())
                                })?;
                            }
                            Some(())
                        })?,
                        _ => {}
                    }
                    Some(())
                })?,
                _ => {}
            }
            Some(())
        })?;
        if samples == 0 {
            return Some(());
        }
        match &handler? {
            b"soun" => *audio = true,
            b"vide" => {
                let h = header?;
                let offset = match self.read::<1>(h, 0)?[0] {
                    0 => 76,
                    1 => 88,
                    _ => return None,
                };
                let w = u32::from_be_bytes(self.read(h, offset)?) >> 16;
                let h = u32::from_be_bytes(self.read(h, offset + 4)?) >> 16;
                if w == 0 || h == 0 {
                    return None;
                }
                if video.is_none_or(|(x, y)| w * h > x * y) {
                    *video = Some((w, h));
                }
            }
            _ => {}
        }
        Some(())
    }

    /// CC-84. Parse ordinary RIFF WAV PCM or IEEE floating-point data. Check
    /// declared alignment and byte rate before deriving time from sample frames.
    fn wav(&mut self, all: Span, first: [u8; 12]) -> Option<MediaInfo> {
        let end = u64::from(u32::from_le_bytes(first[4..8].try_into().ok()?)) + 8;
        if end > all.end {
            return None;
        }
        let mut area = Span { start: 12, end };
        let mut spec = None;
        let mut bytes = None;
        while area.start < end {
            let tag = self.read::<4>(area, 0)?;
            let size = u64::from(u32::from_le_bytes(self.read(area, 4)?));
            let data = Span {
                start: area.start + 8,
                end: area.start + 8 + size,
            };
            if data.end > area.end {
                return None;
            }
            match &tag {
                b"fmt " => {
                    let encoding = u16::from_le_bytes(self.read(data, 0)?);
                    let channels = u32::from(u16::from_le_bytes(self.read(data, 2)?));
                    let hz = u32::from_le_bytes(self.read(data, 4)?);
                    let rate = u32::from_le_bytes(self.read(data, 8)?);
                    let block = u32::from(u16::from_le_bytes(self.read(data, 12)?));
                    let bits = u16::from_le_bytes(self.read(data, 14)?);
                    if !matches!((encoding, bits), (1, 8 | 16 | 24 | 32) | (3, 32 | 64))
                        || block == 0
                        || block != channels * u32::from(bits / 8)
                        || rate != hz.checked_mul(block)?
                        || spec.is_some()
                    {
                        return None;
                    }
                    spec = Some((u64::from(block), hz));
                }
                b"data" if bytes.is_none() => bytes = Some(size),
                b"data" => return None,
                _ => {}
            }
            area.start = data.end + (size & 1);
        }
        let (block, rate) = spec?;
        if bytes? % block != 0 {
            return None;
        }
        Some(MediaInfo {
            duration_ms: milliseconds(bytes? / block, rate)?,
            width: 0,
            height: 0,
            format: "WAV".into(),
        })
    }
}

/// CC-26 / CC-84. Round display time once using a wide intermediate.
/// These millisecond values must not be used as canonical timeline clocks.
fn milliseconds(ticks: u64, scale: u32) -> Option<u64> {
    let hz = u128::from(scale);
    let ms = (u128::from(ticks) * 1000 + hz / 2).checked_div(hz)?;
    if ms == 0 {
        return None;
    }
    u64::try_from(ms).ok()
}
