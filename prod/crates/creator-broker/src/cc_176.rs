//! CC-176 · manim_propose_dependencies — Propose app-managed dependency changes
//! Assignment: planning/tickets/CC-176.md
//! Prerequisites: CC-148, CC-154, CC-165

use crate::cc_154::{CANCELLED, CONFLICT, CORRUPT, DENIED, Host, INVALID, RUNTIME, Reply, STORAGE};
use creator_contracts::{TaskContext, domain::ToolInvocation};
use rusqlite::{OptionalExtension, Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, sync::atomic::Ordering};

/// CC-176 · manim_propose_dependencies — Propose app-managed dependency changes
///
/// Record a dependency request and proposed pinned lockfile change. Never install packages, run a shell, fetch a user-supplied URL, or modify a runtime implicitly. Existing authorization may cover the proposal. The host decides the next app-managed step.
///
/// Produce a reviewable dependency proposal separate from installation.
///
/// # Implementation checklist
/// - [ ] `CC-176.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/14. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-176.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, requests, idempotency_key.
/// - [ ] `CC-176.03` Resolve the immutable project and request set.
/// - [ ] `CC-176.04` Describe pinned lock changes with source and hashes.
/// - [ ] `CC-176.05` Preserve the current runtime while the host manager evaluates the request.
/// - [ ] `CC-176.06` Reject implicit fetching or shell execution.
/// - [ ] `CC-176.07` The separate host dependency manager must enforce exact pins, hashes, provenance and applicable authorization before installing. It creates a new runtime pin. It never changes the pin used by a running job.
/// - [ ] `CC-176.08` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Propose an untrusted dependency and verify no network call, package installation or active pin mutation occurs.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_propose_dependencies(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    tx: &Transaction<'_>,
    call: &ToolInvocation,
) -> Reply {
    let (inventory, doc) = crate::cc_165::manim_inspect_project(ctx, host, args, true)?;
    let pin = &doc["runtime_pin"];
    let id = pin["runtime_pin_id"].as_str().ok_or(CORRUPT)?;
    let approved = host.pins.get(id).ok_or(DENIED)?;
    let manifest: String = tx
        .query_row(
            "SELECT manifest FROM scene_runtime_v1 WHERE pin=?1",
            [id],
            |row| row.get(0),
        )
        .map_err(|_| RUNTIME)?;
    if Sha256::digest(&manifest)[..] != approved[..] {
        return Err(CORRUPT);
    }
    let catalog: Value = serde_json::from_str(&manifest).map_err(|_| CORRUPT)?;
    let original = doc["lock"].as_str().ok_or(CORRUPT)?;
    if catalog["runtime"]["pin"] != *pin
        || catalog["lock"] != original
        || pin["dependency_lock_sha256"] != format!("{:x}", Sha256::digest(original))
    {
        return Err(CORRUPT);
    }
    let runtime = crate::cc_162::manim_get_runtime(host, &json!({"runtime_pin_id":id}))?;
    if runtime["runtimes"][0]["availability"] != "available" {
        return Err(RUNTIME);
    }
    let proposal = format!(
        "{:x}",
        Sha256::digest(
            json!([
                host.principal,
                host.project.to_string(),
                call.name,
                args["project_id"],
                args["idempotency_key"]
            ])
            .to_string()
        )
    );
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS scene_proposal_v1(
        id TEXT PRIMARY KEY, request BLOB NOT NULL, review TEXT NOT NULL) WITHOUT ROWID",
    )
    .map_err(|_| STORAGE)?;
    let saved: Option<(Vec<u8>, String)> = tx
        .query_row(
            "SELECT request,review FROM scene_proposal_v1 WHERE id=?1",
            [&proposal],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()
        .map_err(|_| STORAGE)?;
    if let Some((digest, review)) = saved {
        if digest != call.request_digest {
            return Err(CONFLICT);
        }
        let mut review: Value = serde_json::from_str(&review).map_err(|_| CORRUPT)?;
        if review["snapshot"] != inventory["snapshot"]
            || review["receipt"]["proposal_id"] != proposal
        {
            return Err(CORRUPT);
        }
        return Ok(review["receipt"].take());
    }
    // Only resolve exact artifacts attested by the host's platform catalog.
    // A model can request a capability, never supply provenance or a hash.
    let mut lock: Value = serde_json::from_str(original).map_err(|_| CORRUPT)?;
    if !lock.is_object()
        || lock.get("dependencies").is_some_and(|v| !v.is_object())
        || catalog
            .get("dependency_catalog")
            .is_some_and(|v| !v.is_object())
    {
        return Err(CORRUPT);
    }
    let mut seen = BTreeSet::new();
    let mut resolved = Vec::new();
    let mut requested = Vec::new();
    let mut missing = false;
    let mut changed = false;
    for request in args["requests"].as_array().ok_or(INVALID)? {
        if ctx.cancelled.load(Ordering::Acquire) {
            return Err(CANCELLED);
        }
        let kind = request["ecosystem"].as_str().ok_or(INVALID)?;
        let name = request["name"].as_str().ok_or(INVALID)?;
        let version = request["requested_version"].as_str();
        if !name
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
            || !name
                .as_bytes()
                .last()
                .is_some_and(u8::is_ascii_alphanumeric)
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            || version.is_some_and(|v| {
                v.is_empty()
                    || !v
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b".+-_!~<>=,*".contains(&b))
            })
        {
            return Err(INVALID);
        }
        let normalized = name
            .split(['.', '_', '-'])
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-")
            .to_ascii_lowercase();
        let key = format!("{kind}:{normalized}");
        if !seen.insert(key.clone()) {
            return Err(INVALID);
        }
        let matches = |item: &Value| {
            item["version"]
                .as_str()
                .is_some_and(|v| version.is_none_or(|s| s.strip_prefix("==").unwrap_or(s) == v))
        };
        let available = &catalog["dependency_catalog"][&key];
        let current = &lock["dependencies"][&key];
        let (candidate, availability) = if matches(current) {
            (current, "installed")
        } else if matches(available) {
            changed = true;
            lock["dependencies"][&key] = available.clone();
            (available, "available_in_app_catalog")
        } else {
            missing = true;
            (&Value::Null, "unresolved")
        };
        // Keep only dependency selectors and approved source IDs on disk.
        // Free-form reasons may contain private user text or credentials.
        requested.push(json!({"key":key,"version":version,"source":candidate["source"]}));
        resolved.push(json!({"name":name,"candidate_version":candidate["version"],
            "artifact_sha256":candidate["artifact_sha256"],"availability":availability}));
    }
    let proposed = if missing {
        None
    } else if changed {
        Some(lock.to_string())
    } else {
        Some(original.to_owned())
    };
    let digest = proposed
        .as_ref()
        .map(|s| format!("{:x}", Sha256::digest(s)));
    let receipt = json!({"proposal_id":proposal,"status":if missing{"requires_resolution"}else{"proposed"},
        "authorization":if changed||missing{"additional_authorization_required"}else{"covered_by_current_scope"},
        "requested_dependencies":resolved,"affected_runtime_pin_id":id,"proposed_new_lock_sha256":digest,
        "next_action":if missing{"app_managed_resolution"}else if changed{"request_user_decision"}else{"none"},
        "installed_anything":false});
    let review = json!({"snapshot":inventory["snapshot"],"requests":requested,"proposed_lock":proposed,"receipt":receipt});
    tx.execute(
        "INSERT INTO scene_proposal_v1 VALUES(?1,?2,?3)",
        params![proposal, call.request_digest.as_slice(), review.to_string()],
    )
    .map_err(|_| STORAGE)?;
    Ok(receipt)
}
