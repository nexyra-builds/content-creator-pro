//! CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker
//! Assignment: planning/tickets/CC-170.md
//! Prerequisites: CC-149, CC-150, CC-151, CC-154, CC-169

use crate::cc_154::*;
use creator_contracts::TaskContext;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker
///
/// Run explicitly requested project-module imports or scene factories in an isolated worker and register renderable scene IDs. This supports imported/generated scene classes that static discovery cannot resolve. It executes Python and is never a read-only inspection.
///
/// Register executable or factory-generated scenes within a pinned isolated worker.
///
/// # Implementation checklist
/// - [ ] `CC-170.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/8. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-170.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, entrypoints, resource_budget_profile_id, idempotency_key.
/// - [ ] `CC-170.03` Use explicit entrypoints and a resource profile.
/// - [ ] `CC-170.04` Track asynchronous discovery by job ID.
/// - [ ] `CC-170.05` Persist a replay locator containing file, factory, parameters and scene key.
/// - [ ] `CC-170.06` Re-resolve at the same pin without passing Python objects to the host.
/// - [ ] `CC-170.07` Module-export discovery may return imported or dynamically created scene classes. Factory discovery calls the named project function with JSON data and accepts its mapping of stable scene keys to supported scene classes/factories. Validate engine compatibility in the worker.
/// - [ ] `CC-170.08` Persist a host-owned replay locator containing the entrypoint file ID, source revision, export/factory name, factory parameters/hash and stable returned scene key. The render worker resolves that locator again under the same pin. Never serialize executable Python objects into the host process.
/// - [ ] `CC-170.09` If the source/runtime changes or replay no longer resolves the registered scene key, reject the render and require rediscovery instead of silently selecting another scene.
/// - [ ] `CC-170.10` Poll manim_job_status for the completed discovery receipt and registered scene IDs. Genuine OS isolation and declared resource budgets are mandatory. Static scanning is not an execution sandbox.
/// - [ ] `CC-170.11` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Change a factory output or its pin and require rediscovery. Ensure no fallback to a different class.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_discover_scenes(
    ctx: &TaskContext,
    snapshot: &Value,
    entries: &Value,
    reported: &Value,
) -> Reply {
    let mut scenes = Vec::new();
    let mut locators = std::collections::BTreeMap::new();
    for row in reported.as_array().ok_or(CORRUPT)? {
        if ctx.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let index = row["entry"].as_u64().ok_or(CORRUPT)? as usize;
        let entry = entries.get(index).ok_or(CORRUPT)?;
        let factory = entry["kind"] == "factory";
        let key = row["key"].as_str().ok_or(CORRUPT)?;
        let class = row["class"].as_str().ok_or(CORRUPT)?;
        if [class, key].iter().any(|s| {
            s.is_empty()
                || s.len() > 256
                || s.contains(['/', '\\', ':'])
                || s.chars().any(char::is_control)
        }) || !factory && entry.get("export_name").is_some_and(|n| n != key)
        {
            return Err(CORRUPT);
        }
        let locator = json!({"snapshot":snapshot,"entry":entry,"key":key,"class":class,
            "parameters_hash":format!("{:x}",Sha256::digest(entry["parameters"].to_string()))});
        let id = format!("{:x}", Sha256::digest(locator.to_string()));
        if locators.insert(id.clone(), locator).is_some() {
            return Err(INVALID);
        }
        scenes.push(json!({"scene_id":id,"module_file_id":entry["file_id"],"class_name":class,
            "discovery":if factory{"runtime_factory"}else{"runtime_module"},"runtime_resolution_required":true,
            "source_revision":snapshot["revision"],"replay_locator_id":id}));
    }
    Ok(json!({"scenes":scenes,"locators":locators}))
}

// The fixed entry module and the JSON request are separate read-only files.
// Both validation and rendering replay the exact same selection inside isolation.
pub(crate) const RESOLVER: &str = r#"import sys, json, pathlib, importlib.util, functools, contextlib
root = pathlib.Path(__file__).parent
sys.path.insert(0,str(root))
data = json.loads((root / "_nx_request.py").read_text(encoding="utf-8"))
with contextlib.redirect_stdout(sys.stderr):
    if data["community"]:
        from manim import Scene
    else:
        if data["mode"] != "render" and sys.platform.startswith("linux"):
            import moderngl
            moderngl.create_standalone_context = functools.partial(moderngl.create_standalone_context, backend="egl")
        from manimlib import Scene
    rows = []
    for i, entry in enumerate(data["entries"]):
        path = root / entry["path"]
        name = ".".join(path.relative_to(root).with_suffix("").parts)
        spec = importlib.util.spec_from_file_location(name,path)
        module = importlib.util.module_from_spec(spec)
        sys.modules[name] = module
        spec.loader.exec_module(module)
        factory = entry["kind"] == "factory"
        if factory:
            values = getattr(module,entry["callable_name"])(entry["parameters"])
            if not isinstance(values,dict): raise TypeError()
        elif "export_name" in entry:
            values = {entry["export_name"]: getattr(module,entry["export_name"])}
        else:
            values = dict(vars(module))
        if data["key"] is not None:
            values = {data["key"]:values[data["key"]]}
        for key, obj in values.items():
            if factory and not isinstance(obj,type) and callable(obj):
                obj = obj()
            if not isinstance(obj,type) or not issubclass(obj,Scene) or obj is Scene:
                if factory or "export_name" in entry or data["key"] is not None: raise TypeError()
                continue
            if not isinstance(key,str) or not key: raise ValueError()
            rows.append(dict(entry=i,key=key,**{"class":obj.__name__}))
            if data["key"] is not None:
                if obj.__name__ != data["class"]: raise LookupError()
                selected = obj
    if data["key"] is not None:
        config = data["scene_configuration"]
        kwargs = data["constructor_argument"]
        if data["asset_manifest"]:
            config["asset_manifest"] = {k:str(root / "_nx_assets" / v) for k,v in data["asset_manifest"].items()}
        config["__module__"] = __name__
        if kwargs:
            config["__init__"] = functools.partialmethod(selected.__init__,**kwargs)
        Scene = selected
    else:
        config = {}
class NexyraScene(Scene):
    locals().update(config)
if data["mode"] == "runtime":
    with contextlib.redirect_stdout(sys.stderr):
        if data["community"]:
            from manim import tempconfig
            with tempconfig({"dry_run":True, "preview":False}):
                NexyraScene(skip_animations=True).render()
        else:
            NexyraScene(skip_animations=True).run()
if data["mode"] != "render":
    print(json.dumps(rows),flush=True)
"#;
