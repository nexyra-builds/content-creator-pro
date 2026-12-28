//! CC-84. Content detection and bounded decoding stay in the isolated worker.
//! Only the explicit local input handle can be read; no external SVG resources.
use creator_probe::MediaInfo;
use std::path::Path;

pub fn inspect(path: &Path) -> Result<MediaInfo, String> {
    creator_probe::inspect_local(path, None)
}
