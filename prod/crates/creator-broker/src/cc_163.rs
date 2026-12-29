//! CC-163 · manim_search_reference — Search or read pinned reference material
//! Assignment: planning/tickets/CC-163.md
//! Prerequisites: CC-154, CC-162

use crate::cc_154::{CANCELLED, CORRUPT, Host, INVALID, MISSING, Reply};
use creator_contracts::TaskContext;
use rusqlite::params;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::sync::atomic::Ordering;

/// CC-163 · manim_search_reference — Search or read pinned reference material
///
/// Search or expand the local documentation/source index for the exact engine pin. Return provenance and source ranges. No live web lookup, external URL fetching or code execution.
///
/// Return traceable version-specific API examples for the chosen renderer.
///
/// # Implementation checklist
/// - [ ] `CC-163.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/1. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-163.02` Check host authorization and resource scope on each invocation. Required input fields include runtime_pin_id, request.
/// - [ ] `CC-163.03` Resolve the reference index by exact runtime pin.
/// - [ ] `CC-163.04` Support search and expansion with provenance and source ranges.
/// - [ ] `CC-163.05` Keep lookups local and read-only.
/// - [ ] `CC-163.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Query two different engine pins and reject a missing index without substituting current web documentation.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_search_reference(ctx: &TaskContext, host: &Host<'_>, args: &Value) -> Reply {
    let runtime = crate::cc_162::manim_get_runtime(host, args)?;
    let record = &runtime["runtimes"][0];
    let index = &record["capabilities"]["reference_index_id"];
    let pin = args["runtime_pin_id"].as_str().ok_or(INVALID)?;
    let manifest: String = host
        .registry
        .query_row(
            "SELECT manifest FROM scene_runtime_v1 WHERE pin=?1",
            [pin],
            |row| row.get(0),
        )
        .map_err(|_| MISSING)?;
    if host.pins.get(pin) != Some(&<[u8; 32]>::from(Sha256::digest(&manifest))) {
        return Err(CORRUPT);
    }
    let catalog: Value = serde_json::from_str(&manifest).map_err(|_| CORRUPT)?;
    let indexed = catalog["references"]
        .as_array()
        .ok_or(MISSING)?
        .iter()
        .map(|v| (v["id"].as_str().unwrap_or_default(), v))
        .collect::<std::collections::BTreeMap<_, _>>();
    let request = &args["request"];
    let read = request["kind"] == "read";
    let term = request["query"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if !read && term.is_empty() {
        return Err(INVALID);
    }
    let collections = request["collections"].as_array();
    let cursor = |id: &str| {
        format!(
            "{:x}",
            Sha256::digest(json!([pin, index, term, collections, id]).to_string())
        )
    };
    let mut after = request["cursor"].as_str();
    let mut next = None;
    let mut results = Vec::new();
    let mut query = host
        .registry
        .prepare(
            "SELECT id,kind,title,body,digest FROM scene_reference_v1
     WHERE pin=?1 AND (?2 IS NULL OR id=?2) ORDER BY id",
        )
        .map_err(|_| MISSING)?;
    let mut rows = query
        .query(params![pin, request["reference_id"].as_str()])
        .map_err(|_| MISSING)?;
    let mut any = false;
    while let Some(row) = rows.next().map_err(|_| CORRUPT)? {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        any = true;
        let field = |i: usize| {
            row.get_ref(i)
                .map_err(|_| CORRUPT)?
                .as_str()
                .map_err(|_| CORRUPT)
        };
        let id = field(0)?;
        if let Some(token) = after {
            if token != cursor(id) {
                continue;
            }
            after = None;
        }
        let kind = field(1)?;
        if collections.is_some_and(|kinds| !kinds.iter().any(|v| v == kind)) {
            continue;
        }
        let title = field(2)?;
        let body = field(3)?;
        let digest = field(4)?;
        let source = indexed.get(id).ok_or(CORRUPT)?;
        if source["kind"] != kind || source["title"] != title || source["sha256"] != digest {
            return Err(CORRUPT);
        }
        let total = body.split_inclusive('\n').count().max(1);
        let (start, end) = if read {
            if let Some(range) = request.get("line_range") {
                (
                    range["start_line"].as_u64().ok_or(INVALID)? as usize,
                    range["end_line"].as_u64().ok_or(INVALID)? as usize,
                )
            } else {
                (1, total)
            }
        } else {
            let Some(hit) = body
                .split_inclusive('\n')
                .position(|line| line.to_lowercase().contains(&term))
                .or_else(|| title.to_lowercase().contains(&term).then_some(0))
            else {
                continue;
            };
            (hit.saturating_sub(2) + 1, (hit + 3).min(total))
        };
        if start == 0 || end < start || end > total {
            return Err(INVALID);
        }
        if results.len() == 20 {
            next = Some(cursor(id));
            break;
        }
        if format!("{:x}", Sha256::digest(body)) != digest {
            return Err(CORRUPT);
        }
        let text: String = body
            .split_inclusive('\n')
            .skip(start - 1)
            .take(end - start + 1)
            .collect();
        results.push(json!({"reference_id":id,"kind":kind,"title":title,"source_commit":record["pin"]["source_commit"],
      "document_sha256":digest,"line_range":{"start_line":start,"end_line":end},"text":text,"complete_document":start==1&&end==total}));
    }
    if !any {
        return Err(MISSING);
    }
    if after.is_some() {
        return Err(INVALID);
    }
    Ok(
        json!({"runtime_pin_id":pin,"engine":runtime["selected_engine"],"reference_index_id":index,"results":results,"next_cursor":next}),
    )
}
