//! CC-162 · manim_get_runtime — Inspect Manim runtimes
//! Assignment: planning/tickets/CC-162.md
//! Prerequisites: CC-148, CC-154

use crate::cc_154::{CORRUPT, Host, RUNTIME, Reply};
use creator_animation_api::cc_148::RECORD;
use rusqlite::OptionalExtension;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// CC-162 · manim_get_runtime — Inspect Manim runtimes
///
/// Report the selected engine and exact available runtime pins/capabilities. ManimGL is the first-class target. Do not install, upgrade, run project code or silently select Manim Community.
///
/// Expose the exact installed engine pin, capabilities and availability without changing the installation.
///
/// # Implementation checklist
/// - [ ] `CC-162.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/0. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-162.02` Check host authorization and resource scope on each invocation. Required input fields include engine.
/// - [ ] `CC-162.03` Resolve only the requested engine and optional pin.
/// - [ ] `CC-162.04` Report dependency and renderer availability from the runtime registry.
/// - [ ] `CC-162.05` Do not install or execute project code.
/// - [ ] `CC-162.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Request an unknown pin and verify an actionable availability result and zero filesystem mutations.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
///
/// Called only through the broker. A missing engine never selects another family.
pub(crate) fn manim_get_runtime(host: &Host<'_>, args: &Value) -> Reply {
    let engine = args["engine"].as_str();
    let requested = args["runtime_pin_id"].as_str();
    let mut runtimes = vec![];
    let mut default = None;
    if host.pins.is_empty() && requested.is_none() {
        return Ok(
            json!({"selected_engine":engine.ok_or(RUNTIME)?,"default_runtime_pin_id":null,"runtimes":[]}),
        );
    }
    let mut lookup = host
        .registry
        .prepare(
            "SELECT r.record,r.manifest,r.pin=d.pin,
     coalesce((SELECT sum(length(bytes)) FROM scene_image_v1 WHERE pin=r.pin),0),r.bytes
     FROM scene_runtime_v1 r LEFT JOIN scene_default_v1 d ON r.engine=d.engine
     WHERE r.pin=?1 AND (?2 IS NULL OR r.engine=?2)",
        )
        .map_err(|_| RUNTIME)?;
    for (pin, digest) in host.pins {
        if requested.is_some_and(|p| p != pin) {
            continue;
        }
        let row = lookup
            .query_row(rusqlite::params![pin, engine], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<bool>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .optional()
            .map_err(|_| CORRUPT)?;
        let Some((record, manifest, active, actual, expected)) = row else {
            continue;
        };
        if <[u8; 32]>::from(Sha256::digest(&manifest)) != *digest {
            return Err(CORRUPT);
        }
        let catalog: Value = serde_json::from_str(&manifest).map_err(|_| CORRUPT)?;
        let mut item: Value = serde_json::from_str(&record).map_err(|_| CORRUPT)?;
        if !RECORD.as_ref().is_ok_and(|s| s.is_valid(&item))
            || catalog["runtime"] != item
            || item["pin"]["runtime_pin_id"] != *pin
            || engine.is_some_and(|e| item["pin"]["engine"] != e)
            || catalog["bytes"] != expected
        {
            return Err(CORRUPT);
        }
        if actual != expected {
            item["availability"] = json!("missing");
        } else if catalog["arch"] != std::env::consts::ARCH || catalog["os"] != std::env::consts::OS
        {
            item["availability"] = json!("incompatible");
        } else if active == Some(true) {
            default = Some(pin);
        }
        runtimes.push(item);
    }
    if requested.is_some() && runtimes.is_empty() {
        return Err(RUNTIME);
    }
    let selected = engine
        .map(Value::from)
        .or_else(|| runtimes.first().map(|v| v["pin"]["engine"].clone()))
        .ok_or(RUNTIME)?;
    Ok(json!({"selected_engine":selected,"default_runtime_pin_id":default,"runtimes":runtimes}))
}
