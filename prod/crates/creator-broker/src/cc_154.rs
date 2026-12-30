//! CC-154 · Implement the provider-neutral Manim dispatch boundary
//! Assignment: planning/tickets/CC-154.md
//! Prerequisites: CC-146

use creator_animation_api::cc_148::CONTRACTS;
use creator_contracts::{
    Failure, TaskContext,
    domain::{Digest, ToolInvocation, ToolScope},
};
use rusqlite::{Connection, Transaction, TransactionBehavior};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use std::{
    collections::BTreeMap,
    sync::{LazyLock, atomic::Ordering},
    time::SystemTime,
};

/// CC-154. All handles are injected by the local host. Use one archive
/// connection per worker. No path, grant or principal is deserialized from arguments.
pub struct Host<'a> {
    /// CC-170–179. Omitted on restricted provider connections.
    pub session: Option<&'a crate::cc_172::Session>,
    pub principal: &'a str,
    pub project: u128,
    pub revision: u64,
    pub scope: &'a ToolScope,
    pub current: &'a dyn Fn() -> bool,
    pub archive: &'a Connection,
    pub registry: &'a Connection,
    /// Pin IDs and catalog digests approved for this task.
    pub pins: &'a BTreeMap<String, Digest>,
    /// Project ID to authorized immutable revision numbers and source digests.
    pub projects: &'a BTreeMap<String, BTreeMap<i64, Digest>>,
    pub selection: Option<&'a crate::cc_164::Timeline<'a>>,
    pub assets: &'a BTreeMap<String, Asset<'a>>,
}
pub struct Asset<'a> {
    pub metadata: &'a Value,
    pub content: Option<&'a [u8]>,
}

pub(crate) type Error = (&'static str, &'static str);
pub(crate) type Reply = Result<Value, Error>;
pub(crate) const DENIED: Error = ("UNAUTHORIZED", "This request is outside the current grant.");
pub(crate) const INVALID: Error = (
    "INVALID_INPUT",
    "Check the arguments, ranges and resource identifiers.",
);
pub(crate) const CORRUPT: Error = (
    "VALIDATION_FAILED",
    "The stored resource failed validation. Restore the verified copy.",
);
pub(crate) const CONFLICT: Error = (
    "REVISION_CONFLICT",
    "Refresh the revision or use a new key for a different operation.",
);
pub(crate) const STORAGE: Error = ("RESOURCE_EXHAUSTED", "Check local storage and retry.");
pub(crate) const CANCELLED: Error = ("JOB_CANCELLED", "Operation cancelled.");
pub(crate) const MISSING: Error = (
    "NOT_FOUND",
    "The requested revision or resource is missing.",
);
pub(crate) const RUNTIME: Error = (
    "RUNTIME_UNAVAILABLE",
    "Choose an installed, authorized runtime pin for this engine.",
);

struct Contract {
    input: jsonschema::Validator,
    output: jsonschema::Validator,
    definition: Value,
}
const IMPLEMENTED: [&str; 19] = [
    "manim_discover_scenes",
    "manim_render",
    "manim_job_status",
    "manim_cancel_job",
    "manim_preview_frames",
    "manim_expose_controls",
    "manim_insert_timeline",
    "manim_update_timeline",
    "manim_get_runtime",
    "manim_search_reference",
    "manim_read_selection",
    "manim_inspect_project",
    "manim_read_files",
    "manim_create_project",
    "manim_apply_files",
    "manim_list_scenes",
    "manim_validate_scene",
    "manim_propose_dependencies",
    "manim_restore_revision",
];

/// CC-154 · Implement the provider-neutral Manim dispatch boundary
///
/// All callers need the same host authorization and complete schema validation regardless of the model’s tool dialect.
///
/// Every tool call has a scoped identity, a validated result and traceable runtime behavior.
///
/// # Implementation checklist
/// - [ ] `CC-154.01` Load all 19 Draft 2020-12 input and output contracts with local references.
/// - [ ] `CC-154.02` Return exactly one typed success or error with metadata.
/// - [ ] `CC-154.03` Validate permissions, semantic ranges, hashes and expected revisions beyond schema checks.
/// - [ ] `CC-154.04` Resolve file IDs and creation paths under the authorized root.
/// - [ ] `CC-154.05` Deduplicate retries by operation and key and reject conflicting payloads.
/// - [ ] `CC-154.06` Keep read-only calls nonexecuting and separate asynchronous job states.
/// - [ ] `CC-154.07` Expose only relevant normalized tools to each adapter.
///
/// # Required behavior and failure handling
/// Exercise every schema with valid, missing, malformed and unauthorized arguments. Try a project symlink escape and duplicate mutation. Assert no unauthorized I/O or second revision.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// Pass None to negotiate the tool list. A call binds the host's invocation
/// to SHA-256 of the compact JSON arguments. A wire reply is always validated
/// before it leaves the broker, including failure and replay replies.
pub fn authorize_animation_call(
    ctx: &TaskContext,
    host: &Host<'_>,
    request: Option<(&ToolInvocation, &Value)>,
) -> Result<Value, Failure> {
    // Only the embedded, versioned manifest is compiled. Network and filesystem
    // resolvers are disabled. Inline its local references for adapter discovery.
    static REGISTRY: LazyLock<Result<BTreeMap<String, Contract>, Failure>> = LazyLock::new(|| {
        let invalid = Failure::Invalid("Invalid embedded Manim contracts");
        let tools = CONTRACTS["tools"]
            .as_array()
            .filter(|v| v.len() == 19)
            .ok_or(invalid.clone())?;
        let mut registry = BTreeMap::new();
        for t in tools {
            let name = t["name"].as_str().ok_or(invalid.clone())?;
            let compile = |v: &Value| {
                jsonschema::draft202012::options()
                    .should_validate_formats(true)
                    .build(v)
                    .map_err(|_| invalid.clone())
            };
            let input = compile(&t["inputSchema"])?;
            let output = compile(&t["outputSchema"])?;
            let mut parameters = t["inputSchema"].clone();
            parameters
                .as_object_mut()
                .ok_or(invalid.clone())?
                .retain(|k, _| k != "$schema" && k != "$defs");
            let mut stack = vec![&mut parameters];
            while let Some(v) = stack.pop() {
                if let Some(r) = v.get("$ref").and_then(Value::as_str) {
                    let path = r.strip_prefix('#').ok_or(invalid.clone())?;
                    let mut replacement = t["inputSchema"]
                        .pointer(path)
                        .ok_or(invalid.clone())?
                        .clone();
                    if let Some(obj) = v.as_object_mut() {
                        obj.remove("$ref");
                        replacement
                            .as_object_mut()
                            .ok_or(invalid.clone())?
                            .append(obj);
                    }
                    *v = replacement;
                }
                match v {
                    Value::Object(map) => stack.extend(map.values_mut()),
                    Value::Array(a) => stack.extend(a.iter_mut()),
                    _ => {}
                }
            }
            let definition =
                json!({"name":name,"description":t["description"],"parameters":parameters});
            if registry
                .insert(
                    name.to_owned(),
                    Contract {
                        input,
                        output,
                        definition,
                    },
                )
                .is_some()
            {
                return Err(invalid);
            }
        }
        Ok(registry)
    });
    let registry = REGISTRY.as_ref().map_err(Clone::clone)?;
    let scope = host.scope;
    let live = || -> Result<(), Error> {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        if scope.expiry <= SystemTime::now()
            || scope.grant_id.is_empty()
            || host.principal.is_empty()
            || ctx.project != Some(host.project)
            || ctx.revision != Some(host.revision)
            || !(host.current)()
        {
            return Err(DENIED);
        }
        Ok(())
    };
    let Some((call, args)) = request else {
        live().map_err(|(_, msg)| Failure::Invalid(msg))?;
        return Ok(Value::Array(
            IMPLEMENTED
                .iter()
                .filter(|name| scope.allowed_tools.iter().any(|v| v == **name))
                .filter_map(|name| registry.get(*name).map(|c| c.definition.clone()))
                .collect(),
        ));
    };
    // All 19 output contracts share this error envelope, even for unknown names.
    let contract = registry.get(&call.name);
    let validator = &contract
        .or_else(|| registry.get(IMPLEMENTED[0]))
        .ok_or(Failure::Unavailable("Missing tool contract"))?
        .output;
    let metadata = || {
        json!({"request_id":if call.call_id.is_empty(){"invalid-request"}else{&call.call_id},
        "tool_version":CONTRACTS["manifest_version"],"completed_at":chrono::Utc::now().to_rfc3339(),"warnings":[]})
    };
    let dispatch = || -> Reply {
        live()?;
        let c = contract.ok_or(INVALID)?;
        if !scope.allowed_tools.contains(&call.name) {
            return Err(DENIED);
        }
        if call.contract_version != CONTRACTS["manifest_version"]
            || call.call_id.is_empty()
            || !c.input.is_valid(args)
            || call.request_digest != <[u8; 32]>::from(Sha256::digest(args.to_string()))
        {
            return Err(INVALID);
        }
        if !IMPLEMENTED.contains(&call.name.as_str()) {
            return Err((
                "UNSUPPORTED_CAPABILITY",
                "This operation is not available in this build.",
            ));
        }
        if let Some(pin) = args["runtime_pin_id"].as_str()
            && !host.pins.contains_key(pin)
        {
            return Err(RUNTIME);
        }
        if let Some(id) = args["project_id"].as_str()
            && !host.projects.contains_key(id)
        {
            return Err(DENIED);
        }
        let mut write = None;
        let mut start = None;
        let data = match call.name.as_str() {
            "manim_get_runtime" => crate::cc_162::manim_get_runtime(host, args)?,
            "manim_search_reference" => crate::cc_163::manim_search_reference(ctx, host, args)?,
            "manim_read_selection" => crate::cc_164::manim_read_selection(host, args)?,
            "manim_inspect_project" => {
                crate::cc_165::manim_inspect_project(ctx, host, args, false)?.0
            }
            "manim_read_files" => crate::cc_166::manim_read_files(ctx, host, args, None)?,
            "manim_list_scenes" => crate::cc_169::manim_list_scenes(ctx, host, args)?,
            "manim_discover_scenes" | "manim_render" | "manim_validate_scene"
                if args["mode"] != "syntax" =>
            {
                crate::cc_171::manim_validate_scene(ctx, host, args, None, call, &mut start)?
            }
            "manim_job_status"
            | "manim_preview_frames"
            | "manim_cancel_job"
            | "manim_insert_timeline"
            | "manim_update_timeline" => {
                let behavior = if matches!(
                    call.name.as_str(),
                    "manim_insert_timeline" | "manim_update_timeline"
                ) {
                    TransactionBehavior::Immediate
                } else {
                    TransactionBehavior::Deferred
                };
                let tx = Transaction::new_unchecked(host.archive, behavior).map_err(|_| STORAGE)?;
                let data = crate::cc_173::manim_job_status(ctx, host, args, &tx, call)?;
                write = Some(tx);
                data
            }
            "manim_expose_controls" => {
                let tx = Transaction::new_unchecked(host.archive, TransactionBehavior::Immediate)
                    .map_err(|_| STORAGE)?;
                let data = crate::cc_177::manim_expose_controls(ctx, host, args, &tx, call)?;
                write = Some(tx);
                data
            }
            "manim_validate_scene" => {
                let tx = Transaction::new_unchecked(host.registry, TransactionBehavior::Immediate)
                    .map_err(|_| STORAGE)?;
                let data = crate::cc_171::manim_validate_scene(
                    ctx,
                    host,
                    args,
                    Some(&tx),
                    call,
                    &mut start,
                )?;
                write = Some(tx);
                data
            }
            "manim_propose_dependencies" => {
                let tx = Transaction::new_unchecked(host.registry, TransactionBehavior::Immediate)
                    .map_err(|_| STORAGE)?;
                let data = crate::cc_176::manim_propose_dependencies(ctx, host, args, &tx, call)?;
                write = Some(tx);
                data
            }
            "manim_create_project" | "manim_apply_files" | "manim_restore_revision" => {
                let tx = Transaction::new_unchecked(host.archive, TransactionBehavior::Immediate)
                    .map_err(|_| STORAGE)?;
                let data = match call.name.as_str() {
                    "manim_create_project" => {
                        crate::cc_167::manim_create_project(ctx, host, args, &tx, call)
                    }
                    "manim_restore_revision" => {
                        crate::cc_180::manim_restore_revision(ctx, host, args, &tx, call)
                    }
                    _ => crate::cc_168::manim_apply_files(ctx, host, args, &tx, call, None),
                }?;
                write = Some(tx);
                data
            }
            _ => return Err(INVALID),
        };
        let reply = json!({"ok":true,"data":data,"meta":metadata()});
        if !validator.is_valid(&reply) {
            return Err(CORRUPT);
        }
        live()?;
        if let Some(tx) = write {
            tx.commit().map_err(|_| STORAGE)?;
        }
        if let Some(sender) = start {
            sender.send(()).map_err(|_| STORAGE)?;
        }
        Ok(reply)
    };
    match dispatch() {
        Ok(reply) => Ok(reply),
        Err((code, message)) => {
            let retryable = matches!(
                code,
                "RESOURCE_EXHAUSTED" | "RUNTIME_UNAVAILABLE" | "DEPENDENCY_MISSING"
            );
            let reply = json!({"ok":false,"error":{"code":code,"message":message,"retryable":retryable,"details":{}},"meta":metadata()});
            if !validator.is_valid(&reply) {
                return Err(Failure::Invalid("Rejected malformed error envelope"));
            }
            Ok(reply)
        }
    }
}
