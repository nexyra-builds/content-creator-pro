//! CC-166 · manim_read_files — Read authorized project files
//! Assignment: planning/tickets/CC-166.md
//! Prerequisites: CC-154, CC-165

use crate::cc_154::{CANCELLED, CORRUPT, DENIED, Host, INVALID, Reply, STORAGE};
use creator_contracts::TaskContext;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::Ordering,
};

/// CC-166 · manim_read_files — Read authorized project files
///
/// Read source/configuration text or return host-managed binary references from an immutable project revision. Address existing files by host-issued file IDs.
///
/// Read chosen text or binary references from a known revision without exposing unrelated paths.
///
/// # Implementation checklist
/// - [ ] `CC-166.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/4. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-166.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, files.
/// - [ ] `CC-166.03` Bind file IDs to the requested revision.
/// - [ ] `CC-166.04` Honor text selection and binary reference semantics.
/// - [ ] `CC-166.05` Preserve Unicode and reject mismatched hashes or unauthorized resources.
/// - [ ] `CC-166.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Try one allowed module and one sibling-project file. The forbidden file must never appear in the response.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_read_files(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    verified_source: Option<&Value>,
) -> Reply {
    let requests = args["files"].as_array().ok_or(INVALID)?;
    // Static discovery supplies one pre-authorized file from its verified
    // inventory. Avoid reloading and indexing the whole project per module.
    let owned;
    let (inventory, binary) = if let Some(file) = verified_source {
        (
            BTreeMap::from([(file["file_id"].as_str().ok_or(CORRUPT)?, file)]),
            &[][..],
        )
    } else {
        let allowed: BTreeSet<_> = host.scope.files.iter().map(|f| f.0.as_str()).collect();
        if requests
            .iter()
            .any(|q| q["file_id"].as_str().is_none_or(|id| !allowed.contains(id)))
        {
            return Err(DENIED);
        }
        owned = crate::cc_165::manim_inspect_project(ctx, host, args, true)?.1;
        let inventory = owned["files"]
            .as_array()
            .ok_or(CORRUPT)?
            .iter()
            .map(|file| Ok((file["file_id"].as_str().ok_or(CORRUPT)?, file)))
            .collect::<Result<BTreeMap<_, _>, crate::cc_154::Error>>()?;
        (
            inventory,
            owned["binary"].as_array().ok_or(CORRUPT)?.as_slice(),
        )
    };
    let mut output = Vec::new();
    let mut chunks = host
        .archive
        .prepare("SELECT data FROM scene_resource_v1 WHERE digest=?1 ORDER BY part")
        .map_err(|_| CORRUPT)?;
    for q in requests {
        let id = q["file_id"].as_str().ok_or(INVALID)?;
        let file = *inventory.get(id).ok_or(DENIED)?;
        let sha = file["sha256"].as_str().ok_or(CORRUPT)?;
        let is_binary = binary.iter().any(|s| s == id);
        if is_binary && q.get("line_range").is_some() {
            return Err(INVALID);
        }
        let (start, end) = match q.get("line_range") {
            Some(r) => (
                r["start_line"].as_u64().ok_or(INVALID)?,
                Some(r["end_line"].as_u64().ok_or(INVALID)?),
            ),
            None => (1, None),
        };
        if start == 0 || end.is_some_and(|last| last < start) {
            return Err(INVALID);
        }
        // Hash the complete file even on range reads. Retain only the requested
        // bytes. Splitting on LF preserves CRLF, Unicode and chunk boundaries.
        let mut rows = chunks.query([sha]).map_err(|_| CORRUPT)?;
        let mut h = Sha256::new();
        let mut bytes = Vec::new();
        let mut size = 0u64;
        let mut line = 1u64;
        let mut count = 1u64;
        while let Some(row) = rows.next().map_err(|_| CORRUPT)? {
            if ctx.cancelled.load(Ordering::Acquire) {
                return Err(CANCELLED);
            }
            let part = row
                .get_ref(0)
                .map_err(|_| CORRUPT)?
                .as_blob()
                .map_err(|_| CORRUPT)?;
            h.update(part);
            size += part.len() as u64;
            if is_binary {
                continue;
            }
            for segment in part.split_inclusive(|b| *b == b'\n') {
                count = line;
                if line >= start && end.is_none_or(|last| line <= last) {
                    bytes.try_reserve(segment.len()).map_err(|_| STORAGE)?;
                    bytes.extend_from_slice(segment);
                }
                if segment.ends_with(b"\n") {
                    line += 1;
                }
            }
        }
        if file["byte_length"] != size || format!("{:x}", h.finalize()) != sha {
            return Err(CORRUPT);
        }
        let content = if is_binary {
            json!({"encoding":"host_reference","resource_id":id,"media_type":file["media_type"]})
        } else {
            let last = end.unwrap_or(count);
            if last > count {
                return Err(INVALID);
            }
            let text = String::from_utf8(bytes).map_err(|_| CORRUPT)?;
            json!({"encoding":"utf-8","text":text,"line_range":{"start_line":start,"end_line":last},"complete":start==1&&last==count})
        };
        output.push(json!({"file":file,"content":content}));
    }
    Ok(json!({"project_id":args["project_id"],"revision":args["revision"],"files":output}))
}
