//! CC-175 · manim_preview_frames — Return actual rendered preview frames
//! Assignment: planning/tickets/CC-175.md
//! Prerequisites: CC-154, CC-157, CC-173

use crate::cc_154::*;
use creator_contracts::TaskContext;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-175 · manim_preview_frames — Return actual rendered preview frames
///
/// Extract requested frames from a verified output and return host image references. Only a vision-capable model receiving image content can visually inspect them. A text-only model receives metadata and must not claim it saw the frames.
///
/// Offer actual frame samples from verified media for deliberate review.
///
/// # Implementation checklist
/// - [ ] `CC-175.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/13. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-175.02` Check host authorization and resource scope on each invocation. Required input fields include output_id, verification_id, frame_indices, background.
/// - [ ] `CC-175.03` Check the receipt and zero-based frame indices.
/// - [ ] `CC-175.04` Honor background preview and optional image delivery.
/// - [ ] `CC-175.05` Provide scoped host references.
/// - [ ] `CC-175.06` Use negotiated vision capabilities and explicit context permissions.
/// - [ ] `CC-175.07` The host determines model capabilities. Caller assertions never grant vision support. Delivering frames does not itself establish that a model/user reviewed them.
/// - [ ] `CC-175.08` Reject out-of-range frame indices. Cache previews by immutable output hash, frame index and display background. Never rerun arbitrary Python to extract a frame.
/// - [ ] `CC-175.09` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Accept indices 0 and 179 for 180 frames, reject 180 and verify a text-only model never receives unauthorized images or claims visual approval.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_preview_frames(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    payload: &Value,
    file: &mut std::fs::File,
) -> Reply {
    use rusqlite::OptionalExtension;
    use std::io::{Read, Seek, SeekFrom};
    let session = host.session.ok_or(DENIED)?;
    let images = session.vision && session.share_images && args["include_images"] == true;
    let output = &payload["output"];
    let count = output["frame_count"].as_u64().ok_or(CORRUPT)?;
    let indices = args["frame_indices"].as_array().ok_or(INVALID)?;
    if indices
        .iter()
        .any(|n| n.as_u64().is_none_or(|n| n >= count))
    {
        return Err(INVALID);
    }
    let w = payload["width"].as_u64().ok_or(CORRUPT)?;
    let h = payload["height"].as_u64().ok_or(CORRUPT)?;
    let bytes = w * h * 4;
    let fps = &output["frame_rate"];
    let denominator = fps["denominator"].as_u64().ok_or(CORRUPT)?;
    let bg = args["background"].as_str().ok_or(INVALID)?;
    let mut frames = Vec::new();
    if images {
        host.registry.execute_batch("CREATE TABLE IF NOT EXISTS scene_preview_v1(id TEXT PRIMARY KEY, owner TEXT, grant_id TEXT, sha TEXT, image BLOB) WITHOUT ROWID").map_err(|_|STORAGE)?;
    }
    for (position, index) in indices.iter().enumerate() {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire)
            || !(host.current)()
            || std::time::SystemTime::now() >= host.scope.expiry
        {
            return Err(CANCELLED);
        }
        let i = index.as_u64().ok_or(INVALID)?;
        let mut image = Value::Null;
        if images {
            let id = format!(
                "{:x}",
                Sha256::digest(
                    json!([
                        host.project.to_string(),
                        host.principal,
                        host.scope.grant_id,
                        output["artifact_manifest_sha256"],
                        index,
                        bg
                    ])
                    .to_string()
                )
            );
            let stored:Option<(String,Vec<u8>)>=host.registry.query_row(
                "SELECT sha,image FROM scene_preview_v1 WHERE id=?1 AND owner=?2 AND grant_id=?3",
                rusqlite::params![id,host.principal,host.scope.grant_id],|r|Ok((r.get(0)?,r.get(1)?))).optional().map_err(|_|STORAGE)?;
            let sha = if let Some((sha, encoded)) = stored {
                if sha != format!("{:x}", Sha256::digest(&encoded)) {
                    return Err(CORRUPT);
                }
                sha
            } else {
                let mut pixels = vec![0; bytes as usize];
                file.seek(SeekFrom::Start(i.checked_mul(bytes).ok_or(INVALID)?))
                    .map_err(|_| STORAGE)?;
                file.read_exact(&mut pixels).map_err(|_| CORRUPT)?;
                if payload["frames"][position] != format!("{:x}", Sha256::digest(&pixels)) {
                    return Err(CORRUPT);
                }
                if bg != "transparent" {
                    for (pos, rgba) in pixels.chunks_exact_mut(4).enumerate() {
                        let x = pos as u64 % w;
                        let y = pos as u64 / w;
                        let level = match bg {
                            "black" => 0u32,
                            "white" => 255,
                            _ if (x / 12 + y / 12) % 2 == 0 => 190,
                            _ => 230,
                        };
                        let a = u32::from(rgba[3]);
                        for c in &mut rgba[..3] {
                            *c = ((u32::from(*c) * a + level * (255 - a) + 127) / 255) as u8;
                        }
                        rgba[3] = 255;
                    }
                }
                let mut encoded = Vec::new();
                let mut encoder = png::Encoder::new(&mut encoded, w as u32, h as u32);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                encoder
                    .write_header()
                    .map_err(|_| STORAGE)?
                    .write_image_data(&pixels)
                    .map_err(|_| STORAGE)?;
                let sha = format!("{:x}", Sha256::digest(&encoded));
                host.registry
                    .execute(
                        "INSERT OR IGNORE INTO scene_preview_v1 VALUES(?1,?2,?3,?4,?5)",
                        rusqlite::params![id, host.principal, host.scope.grant_id, sha, encoded],
                    )
                    .map_err(|_| STORAGE)?;
                sha
            };
            image = json!({"kind":"host_image","resource_id":id,"media_type":"image/png","width":w,"height":h,"sha256":sha});
        }
        frames.push(json!({"output_id":args["output_id"],"frame_index":i,"timestamp":{"numerator":i*denominator,"denominator":fps["numerator"]},
            "image":image,"metadata":{"has_alpha":true,"background":bg,"notes":[]}}));
    }
    Ok(
        json!({"output_id":args["output_id"],"delivery_mode":if images{"image_content"}else{"metadata_only"},
        "consumer_vision_capable":session.vision,"frames":frames,"visual_inspection_completed":false,
        "explanation":if images{"Frame images are available for review."}else{"Only frame metadata was shared."}}),
    )
}
