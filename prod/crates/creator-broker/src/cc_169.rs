//! CC-169 · manim_list_scenes — Discover scene candidates without execution
//! Assignment: planning/tickets/CC-169.md
//! Prerequisites: CC-154, CC-165

use crate::cc_154::{CANCELLED, CORRUPT, DENIED, Host, Reply, STORAGE};
use creator_contracts::TaskContext;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    sync::atomic::Ordering,
};
use tree_sitter::{ParseOptions, Parser};

/// CC-169 · manim_list_scenes — Discover scene candidates without execution
///
/// Scan project syntax and registered scene metadata without importing Python modules. Static discovery may be incomplete. Unresolved inheritance or dynamic factories require isolated runtime validation.
///
/// List static scene candidates without executing imports or factories.
///
/// # Implementation checklist
/// - [ ] `CC-169.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/7. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-169.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision.
/// - [ ] `CC-169.03` Parse the requested revision statically.
/// - [ ] `CC-169.04` Read registered metadata and flag incomplete discovery.
/// - [ ] `CC-169.05` Return structured syntax locations without loading modules.
/// - [ ] `CC-169.06` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Scan a scene containing import side effects and a factory. The static candidate list must never claim to be exhaustive or run the factory.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_list_scenes(ctx: &TaskContext, host: &Host<'_>, args: &Value) -> Reply {
    let (inventory, doc) = crate::cc_165::manim_inspect_project(ctx, host, args, true)?;
    let files = doc["files"].as_array().ok_or(CORRUPT)?;
    let allowed: BTreeSet<_> = host.scope.files.iter().map(|id| id.0.as_str()).collect();
    let modules: Vec<_> = files
        .iter()
        .filter(|file| {
            file["role"] == "python_source"
                || file["logical_path"]
                    .as_str()
                    .is_some_and(|p| p.ends_with(".py"))
        })
        .collect();
    if modules
        .iter()
        .any(|f| f["file_id"].as_str().is_none_or(|id| !allowed.contains(id)))
    {
        return Err(DENIED);
    }
    let mut parser = Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .map_err(|_| CORRUPT)?;
    let mut diagnostics = Vec::new();
    let mut scenes = Vec::new();
    let mut classes = BTreeMap::new();
    let mut dependents: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut resolved = BTreeMap::new();
    let mut queue = VecDeque::new();
    let mut registered = BTreeSet::new();
    let revision = &args["revision"];
    for known in inventory["known_scenes"].as_array().ok_or(CORRUPT)? {
        let id = known["module_file_id"].as_str().ok_or(CORRUPT)?;
        if !allowed.contains(id) {
            return Err(DENIED);
        }
        let name = known["class_name"].as_str().ok_or(CORRUPT)?;
        if known["discovery"] == "registered" && registered.insert((id, name)) {
            scenes.push(known.clone());
        }
    }
    // Keep a single module's verified text and syntax tree live. No Python
    // interpreter, imports, decorators, metaclasses or factories are evaluated.
    for file in modules {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let id = file["file_id"].as_str().ok_or(CORRUPT)?;
        let path = file["logical_path"].as_str().ok_or(CORRUPT)?;
        let module = path
            .trim_end_matches(".py")
            .trim_end_matches("/__init__")
            .replace('/', ".");
        let source = crate::cc_166::manim_read_files(
            ctx,
            host,
            &json!({
                "files":[{"file_id":id}],"project_id":args["project_id"],"revision":revision
            }),
            Some(file),
        )?;
        let text = source["files"][0]["content"]["text"]
            .as_str()
            .ok_or(CORRUPT)?;
        if text.len() > u32::MAX as usize {
            return Err(STORAGE);
        }
        let cancelled = || ctx.cancelled.load(Ordering::Acquire);
        let mut stop = |_: &tree_sitter::ParseState| cancelled();
        let tree = parser
            .parse_with_options(
                &mut |i, _| &text.as_bytes()[i..],
                None,
                Some(ParseOptions::new().progress_callback(&mut stop)),
            )
            .ok_or_else(|| if cancelled() { CANCELLED } else { STORAGE })?;
        let mut aliases = BTreeMap::new();
        let mut cursor = tree.walk();
        loop {
            if cancelled() {
                return Err(CANCELLED);
            }
            let node = cursor.node();
            let pos = node.start_position();
            let mut report = |severity: &str, code: &str, message: &str| {
                diagnostics.push(json!({"severity":severity,"code":code,"message":message,
                    "file_id":id,"line":pos.row+1,"column":pos.column+1,"details_ref":null}));
            };
            let outer = node.parent().and_then(|p| {
                if p.kind() == "decorated_definition" {
                    p.parent()
                } else {
                    Some(p)
                }
            });
            let top = outer.is_some_and(|p| p.kind() == "module");
            if node.is_error() || node.is_missing() {
                report(
                    "error",
                    "PYTHON_SYNTAX",
                    "Check the Python syntax at this location.",
                );
            } else if top && matches!(node.kind(), "import_from_statement" | "import_statement") {
                let from = node
                    .child_by_field_name("module_name")
                    .map(|n| &text[n.byte_range()]);
                let mut walk = node.walk();
                for name in node.children_by_field_name("name", &mut walk) {
                    let original = name.child_by_field_name("name").unwrap_or(name);
                    let imported = &text[original.byte_range()];
                    let alias = name
                        .child_by_field_name("alias")
                        .map(|n| &text[n.byte_range()])
                        .unwrap_or(imported);
                    let origin = match from {
                        Some(v) => format!("{v}.{imported}"),
                        None => imported.to_owned(),
                    };
                    aliases.insert(alias, origin);
                }
            } else if top
                && node.kind() == "class_definition"
                && !node.has_error()
                && let (Some(name), Some(bases)) = (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("superclasses"),
                )
            {
                let name = &text[name.byte_range()];
                let key = format!("{module}.{name}");
                let mut walk = bases.walk();
                let mut has_base = false;
                let mut direct = false;
                for base in bases.named_children(&mut walk) {
                    if matches!(base.kind(), "comment" | "keyword_argument") {
                        continue;
                    }
                    let raw = &text[base.byte_range()];
                    if raw == "object" {
                        continue;
                    }
                    has_base = true;
                    if !matches!(base.kind(), "identifier" | "attribute") {
                        continue;
                    }
                    let prefix = raw.split('.').next().unwrap_or(raw);
                    let qualified = aliases
                        .get(prefix)
                        .map(|v| format!("{v}{}", &raw[prefix.len()..]))
                        .unwrap_or_else(|| raw.to_owned());
                    let root = qualified.split('.').next().unwrap_or("");
                    let leaf = qualified.rsplit('.').next().unwrap_or("");
                    if (!qualified.contains('.') || matches!(root, "manim" | "manimlib"))
                        && matches!(
                            leaf,
                            "Scene"
                                | "MovingCameraScene"
                                | "ThreeDScene"
                                | "ZoomedScene"
                                | "VectorScene"
                                | "LinearTransformationScene"
                                | "SpecialThreeDScene"
                                | "InteractiveScene"
                                | "GraphScene"
                        )
                    {
                        direct = true;
                    } else {
                        let parent = if qualified.contains('.') {
                            qualified
                        } else {
                            format!("{module}.{qualified}")
                        };
                        dependents.entry(parent).or_default().push(key.clone());
                    }
                }
                if has_base {
                    classes.insert(key.clone(), (id, name.to_owned(), pos));
                    if direct {
                        resolved.insert(key.clone(), "static_direct");
                        queue.push_back(key);
                    }
                }
            } else if top
                && matches!(
                    node.kind(),
                    "function_definition"
                        | "if_statement"
                        | "for_statement"
                        | "try_statement"
                        | "with_statement"
                )
            {
                report(
                    "info",
                    "RUNTIME_DISCOVERY_REQUIRED",
                    "A factory or conditional definition may expose additional scenes. Use isolated discovery.",
                );
            } else if node.kind() == "call"
                && node
                    .parent()
                    .is_some_and(|p| matches!(p.kind(), "assignment" | "expression_statement"))
                && node
                    .parent()
                    .and_then(|p| p.parent())
                    .is_some_and(|p| matches!(p.kind(), "module" | "expression_statement"))
            {
                report(
                    "info",
                    "DYNAMIC_CALL",
                    "A call may create scenes at runtime. Static discovery skipped it.",
                );
            }
            if cursor.goto_first_child() {
                continue;
            }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() {
                    break;
                }
            }
            if cursor.depth() == 0 {
                break;
            }
        }
    }
    // Resolve local and imported subclasses without recursion, including cycles.
    while let Some(parent) = queue.pop_front() {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        for child in dependents.remove(&parent).into_iter().flatten() {
            if !resolved.contains_key(&child) {
                resolved.insert(child.clone(), "static_indirect");
                queue.push_back(child);
            }
        }
    }
    for (key, (id, name, pos)) in classes {
        if registered.contains(&(id, name.as_str())) {
            continue;
        }
        let scene = format!(
            "{:x}",
            Sha256::digest(json!([args["project_id"], revision, id, name]).to_string())
        );
        let discovery = if doc["entry_id"] == scene || doc["entry_id"] == key {
            "registered"
        } else if let Some(kind) = resolved.get(&key) {
            *kind
        } else {
            diagnostics.push(json!({"severity":"warning","code":"UNRESOLVED_BASE",
                "message":"Could not resolve this class statically. Use isolated discovery.",
                "file_id":id,"line":pos.row+1,"column":pos.column+1,"details_ref":null}));
            continue;
        };
        scenes.push(json!({"scene_id":scene,"class_name":name,"module_file_id":id,"discovery":discovery,
            "runtime_resolution_required":true,"source_revision":revision,"replay_locator_id":null}));
    }
    Ok(
        json!({"snapshot":inventory["snapshot"],"scenes":scenes,"discovery_complete":diagnostics.is_empty(),
        "diagnostics":diagnostics,"python_executed":false}),
    )
}
