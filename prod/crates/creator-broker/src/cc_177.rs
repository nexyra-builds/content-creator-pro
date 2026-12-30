//! CC-177 · manim_expose_controls — Expose optional editable scene parameters
//! Assignment: planning/tickets/CC-177.md
//! Prerequisites: CC-154, CC-168, CC-171

use crate::cc_154::*;
use creator_contracts::{TaskContext, domain::*};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-177 · manim_expose_controls — Expose optional editable scene parameters
///
/// Attach an optional JSON-Schema parameter form and typed bindings to authored scene code. This is an editable convenience, not a template whitelist or a restriction on Python features. Saving bindings does not execute the scene.
///
/// Bind optional typed visual controls to an exact source revision.
///
/// # Implementation checklist
/// - [ ] `CC-177.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/15. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-177.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, expected_revision, scene_id, parameter_schema, default_values, bindings, idempotency_key.
/// - [ ] `CC-177.03` Validate parameter schema, defaults, bindings and UI hints.
/// - [ ] `CC-177.04` Treat input as data with no Python string interpolation.
/// - [ ] `CC-177.05` Fallback to an editable structured value for unknown controls.
/// - [ ] `CC-177.06` Protect newer manual source changes.
/// - [ ] `CC-177.07` Validate default/current values against the parameter schema. Treat values as data, never Python string interpolation. Unsupported widgets fall back to an editable JSON form without deleting source capabilities.
/// - [ ] `CC-177.08` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Submit an invalid default then a corrected schema. Re-edit the source before applying a stale form and verify rejection.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_expose_controls(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &rusqlite::Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    let query = json!({"project_id":args["project_id"],"revision":args["expected_revision"]});
    let (_, doc) = crate::cc_165::manim_inspect_project(ctx, host, &query, false)?;
    let scan = crate::cc_169::manim_list_scenes(ctx, host, &query)?;
    let scene = if let Some(found) = scan["scenes"]
        .as_array()
        .ok_or(CORRUPT)?
        .iter()
        .find(|s| s["scene_id"] == args["scene_id"])
    {
        found.clone()
    } else {
        let id = args["scene_id"].as_str().ok_or(INVALID)?;
        let stored: String = tx
            .query_row(
                "SELECT locator FROM scene_locator_v1 WHERE id=?1 AND owner=?2",
                rusqlite::params![id, host.principal],
                |r| r.get(0),
            )
            .map_err(|_| MISSING)?;
        let locator: Value = serde_json::from_str(&stored).map_err(|_| CORRUPT)?;
        if format!("{:x}", Sha256::digest(locator.to_string())) != id
            || locator["snapshot"] != scan["snapshot"]
        {
            return Err(CONFLICT);
        }
        json!({"scene_id":id,"class_name":locator["class"],"module_file_id":locator["entry"]["file_id"],"key":locator["key"]})
    };
    let schema = &args["parameter_schema"];
    // No external retrieval, even for a nested reference in provider data.
    let mut stack = vec![schema];
    while let Some(node) = stack.pop() {
        if let Some(obj) = node.as_object() {
            for (key, v) in obj {
                if matches!(key.as_str(), "$id" | "$recursiveRef" | "$dynamicRef")
                    || key == "$ref" && !v.as_str().is_some_and(|p| p.starts_with("#/"))
                {
                    return Err(INVALID);
                }
                stack.push(v);
            }
        } else if let Some(items) = node.as_array() {
            stack.extend(items);
        }
    }
    let validator = jsonschema::draft202012::new(schema).map_err(|_| INVALID)?;
    let defaults = &args["default_values"];
    let current = if doc["parameters"] == json!({}) {
        defaults
    } else {
        &doc["parameters"]
    };
    if !defaults.is_object() || !validator.is_valid(defaults) || !validator.is_valid(current) {
        return Err(INVALID);
    }
    let files = doc["files"].as_array().ok_or(CORRUPT)?;
    let mut targets = std::collections::BTreeSet::new();
    let mut bindings = args["bindings"].clone();
    for binding in bindings.as_array_mut().ok_or(INVALID)? {
        let pointer = binding["parameter_pointer"].as_str().ok_or(INVALID)?;
        let name = binding["target_name"].as_str().ok_or(INVALID)?;
        if defaults.pointer(pointer).is_none()
            || current.pointer(pointer).is_none()
            || name.trim().is_empty()
            || name.starts_with("__")
            || !targets.insert((binding["target"].to_string(), name.to_owned()))
        {
            return Err(INVALID);
        }
        let file = files
            .iter()
            .find(|f| f["file_id"] == binding["source_file_id"] && f["role"] == "python_source")
            .ok_or(DENIED)?;
        if !host
            .scope
            .files
            .iter()
            .any(|f| binding["source_file_id"] == f.0)
        {
            return Err(DENIED);
        }
        binding["path"] = file["logical_path"].clone();
        binding["digest"] = file["sha256"].clone();
    }
    let mut hints = args.get("ui_hints").cloned().unwrap_or(json!([]));
    let mut seen = std::collections::BTreeSet::new();
    for hint in hints.as_array_mut().ok_or(INVALID)? {
        let p = hint["parameter_pointer"].as_str().ok_or(INVALID)?;
        if !seen.insert(p.to_owned()) || hint["label"].as_str().is_none_or(|v| v.trim().is_empty())
        {
            return Err(INVALID);
        }
        let v = current.pointer(p).ok_or(INVALID)?;
        let native = match hint["widget"].as_str() {
            Some("number" | "time") => v.is_number(),
            Some("toggle") => v.is_boolean(),
            Some("text" | "color" | "multiline" | "asset") => v.is_string(),
            Some("auto") => !v.is_array() && !v.is_object(),
            _ => false,
        };
        if !native {
            hint["widget"] = json!("json");
        }
    }
    let module = files
        .iter()
        .find(|f| f["file_id"] == scene["module_file_id"])
        .ok_or(MISSING)?;
    let manifest = json!({"version":1,"scene":scene,"module":module["logical_path"],"digest":module["sha256"],
        "parameter_schema":schema,"default_values":defaults,"bindings":bindings,"ui_hints":hints});
    let mut op = json!({"operation":"add","logical_path":"nexyra-controls.json","role":"parameter_manifest","text":manifest.to_string()});
    if let Some(f) = files.iter().find(|f| f["role"] == "parameter_manifest") {
        op["operation"] = json!("replace");
        op["file_id"] = f["file_id"].clone();
        op["expected_sha256"] = f["sha256"].clone();
    }
    let mut mutation = args.clone();
    mutation["summary"] = json!("Save scene controls");
    mutation["operations"] = json!([op]);
    mutation["current"] = current.clone();
    let result = crate::cc_168::manim_apply_files(ctx, host, &mutation, tx, call, None)?;
    let id = &result["changed_files"][0]["file_id"];
    if !id.is_string() {
        return Err(CORRUPT);
    }
    Ok(
        json!({"previous_revision":args["expected_revision"],"snapshot":result["snapshot"],
        "parameter_manifest_id":id,"parameter_schema_sha256":format!("{:x}",Sha256::digest(schema.to_string())),
        "binding_diagnostics":[],"requires_runtime_validation":true,"replayed_idempotent_result":result["replayed_idempotent_result"]}),
    )
}
