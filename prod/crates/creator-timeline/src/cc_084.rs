//! CC-84 · Import video, audio, images and safe graphics
//! Assignment: planning/tickets/CC-84.md
//! Prerequisites: CC-27, CC-35, CC-51

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-84 · Import video, audio, images and safe graphics
///
/// Media availability must reflect actual streams and preserve source fidelity through editing.
///
/// Dragging files into the library or viewer creates usable references with accurate capabilities.
///
/// # Implementation checklist
/// - [ ] `CC-84.01` Probe supported movie, audio, still, animated illustration, logo and SVG inputs.
/// - [ ] `CC-84.02` Retain stream IDs, original dimensions, orientation, rate, time base, alpha and blend information.
/// - [ ] `CC-84.03` Sanitize SVG and prevent unauthorized external resource resolution.
/// - [ ] `CC-84.04` Identify baked camera and cursor imagery as flattened when metadata is absent.
/// - [ ] `CC-84.05` Stage multi-file drag and drop with per-file errors and no phantom successful assets.
/// - [ ] `CC-84.06` Reuse the original media identity for relinking.
///
/// # Required behavior and failure handling
/// Load transparent media and a flattened MP4, then drop a malformed or externally referencing SVG. Preserve the valid project and never offer a fabricated camera track.
///
/// # Evidence to close
/// Attach a short reproduction, state assertion and before/after evidence from the native UI. Include a regression test for the failure case and reversal where applicable.
pub fn probe_imported_media(
    ctx: &TaskContext,
    granted_path: &Path,
    expected_digest: Option<Digest>,
    pool: Option<&rayon::ThreadPool>,
    progress: impl Fn(u64) + Sync,
    inspect: impl FnOnce() -> Result<creator_probe::MediaInfo, Failure> + Send,
) -> Result<(MediaSource, std::fs::File), Failure> {
    use sha2::{Digest as _, Sha256};
    use std::{fs::File, io::Read, sync::atomic::Ordering};
    const INVALID: Failure = Failure::Invalid("CC-84");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-84");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-84"))
        } else {
            Ok(())
        }
    };
    check()?;
    // Do not wait for a writer when a dropped path names a pipe.
    if !granted_path.metadata().map_err(|_| UNAVAILABLE)?.is_file() {
        return Err(INVALID);
    }
    let mut file = File::open(granted_path).map_err(|_| UNAVAILABLE)?;
    let before = file.metadata().map_err(|_| UNAVAILABLE)?;
    if !before.is_file() || before.len() == 0 {
        return Err(INVALID);
    }
    // CC-84.06 / CC-35.03. Feed the versioned relink hint and the
    // authoritative digest from the same sequential read. Overlapping
    // windows always fit in the first block, in fingerprint order.
    let mut fingerprint = || {
        const WINDOW: u64 = 65_536;
        let window = before.len().min(WINDOW);
        let last = before.len() - window;
        let mut sampled = Sha256::new();
        sampled.update(b"ccp-media-samples/1\0");
        sampled.update(before.len().to_le_bytes());
        let mut digest = Sha256::new();
        let mut buffer = vec![0_u8; before.len().min(3 * WINDOW) as usize];
        let mut remaining = before.len();
        while remaining != 0 {
            check()?;
            let bytes = remaining.min(buffer.len() as u64) as usize;
            file.read_exact(&mut buffer[..bytes])
                .map_err(|_| UNAVAILABLE)?;
            digest.update(&buffer[..bytes]);
            let start = before.len() - remaining;
            let end = start + bytes as u64;
            let mut previous = None;
            for offset in [0, last / 2, last] {
                if previous == Some(offset) {
                    continue;
                }
                previous = Some(offset);
                let lo = offset.max(start);
                let hi = (offset + window).min(end);
                if lo < hi {
                    if lo == offset {
                        sampled.update(offset.to_le_bytes());
                        sampled.update(window.to_le_bytes());
                    }
                    sampled.update(&buffer[(lo - start) as usize..(hi - start) as usize]);
                }
            }
            remaining -= bytes as u64;
            if remaining == 0 || start / 4_194_304 != end / 4_194_304 {
                progress(end);
            }
        }
        let sha256: Digest = digest.finalize().into();
        if expected_digest.is_some_and(|expected| expected != sha256) {
            return Err(INVALID);
        }
        check()?;
        Ok((sha256, sampled.finalize().into()))
    };
    // CC-84.01/.06. Only the desktop's bounded ingest pool can overlap
    // the authorized worker inspection with the single identity pass.
    let (probed, hashes) = match pool {
        Some(pool) => pool.join(inspect, fingerprint),
        None => (Ok(inspect()?), fingerprint()),
    };
    check()?;
    let (sha256, sampled) = hashes?;
    let probed = probed?;
    let same = |metadata: &std::fs::Metadata| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if before.dev() != metadata.dev()
                || before.ino() != metadata.ino()
                || before.ctime() != metadata.ctime()
                || before.ctime_nsec() != metadata.ctime_nsec()
            {
                return false;
            }
        }
        metadata.is_file()
            && before.len() == metadata.len()
            && before.modified().is_ok()
            && before.modified().ok() == metadata.modified().ok()
    };
    if !same(&file.metadata().map_err(|_| UNAVAILABLE)?)
        || !same(&granted_path.metadata().map_err(|_| UNAVAILABLE)?)
    {
        return Err(INVALID);
    }
    // Reject ambiguous track IDs before they can enter an edit or fail
    // revision validation in CC-30. Geometry distinguishes video from audio.
    let mut indices = std::collections::BTreeSet::new();
    let streams = probed
        .streams
        .iter()
        .map(|stream| {
            if !indices.insert(stream.index)
                || (stream.kind == "video" && (stream.width == 0 || stream.height == 0))
            {
                return Err(INVALID);
            }
            Ok(StreamDescriptor {
                index: stream.index,
                device: None,
                codec: stream.codec.clone(),
                time_base: Rate {
                    numerator: NonZeroU32::new(stream.time_base_den).ok_or(INVALID)?,
                    denominator: NonZeroU32::new(stream.time_base_num).ok_or(INVALID)?,
                },
                geometry: (stream.kind == "video").then(|| Rect {
                    origin: Point { x: 0., y: 0. },
                    width: stream.width as f32,
                    height: stream.height as f32,
                }),
            })
        })
        .collect::<Result<Vec<_>, Failure>>()?;
    // Container tracks remain flattened originals. No camera/cursor device or
    // independently editable source is invented from their encoded pixels.
    Ok((
        MediaSource {
            id: SourceId(sha256),
            // CC-30 / CC-36 / CC-84. Keep the user-facing name independently of
            // the packet's safe content-addressed extraction path.
            display_name: granted_path
                .file_name()
                .map(|name| {
                    name.to_string_lossy()
                        .chars()
                        .filter(|ch| !ch.is_control())
                        .collect::<String>()
                })
                .filter(|name| !name.is_empty()),
            original: FileRecord {
                path: granted_path.to_owned(),
                sha256,
                bytes: before.len(),
            },
            streams,
            metadata: Some(MediaMetadata {
                format: probed.format,
                duration_ms: probed.duration_ms,
                width: probed.width,
                height: probed.height,
            }),
            sampled_sha256: Some(sampled),
        },
        file,
    ))
}
