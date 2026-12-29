//! CC-146 · Persist versioned animation source and complete replay metadata
//! Assignment: planning/tickets/CC-146.md
//! Prerequisites: CC-04, CC-30

use creator_contracts::{Failure, TaskContext};
use rusqlite::{Transaction, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::Ordering,
};
use unicode_normalization::UnicodeNormalization;

/// CC-146. Host-owned bindings only. No system paths or connection settings.
pub struct Resource<'a> {
    pub metadata: &'a Value,
    pub bytes: &'a [u8],
    pub binding: &'a str,
}
/// Existing references are taken from a verified revision in this same transaction.
pub enum SourceContent<'a> {
    Bytes(&'a [u8]),
    Archived(&'a Value),
}
pub enum BoundResources<'a> {
    New(Vec<Resource<'a>>),
    Inherited(&'a Value),
}
pub struct SourceFile<'a> {
    pub path: &'a str,
    pub role: &'a str,
    pub media_type: &'a str,
    pub content: SourceContent<'a>,
    pub text: bool,
    /// Class names registered by the host for this exact module, never runtime objects.
    pub registered_classes: Vec<&'a str>,
}
pub struct RevisionInputs<'a> {
    pub project_id: &'a str,
    pub expected_head: u64,
    pub name: &'a str,
    pub runtime_pin: &'a Value,
    pub dependency_lock: &'a str,
    pub entry_id: Option<&'a str>,
    pub seed: u64,
    pub parameters: &'a Value,
    pub files: Vec<SourceFile<'a>>,
    pub resources: BoundResources<'a>,
}

/// CC-146 · Persist versioned animation source and complete replay metadata
///
/// Generated motion is an editable source project with a verified media derivative.
///
/// Reopening a clip recovers the exact scene, assets, controls and working environment.
///
/// # Implementation checklist
/// - [ ] `CC-146.01` Store engine and adapter pins, source tree, entry ID, seed and parameter values.
/// - [ ] `CC-146.02` Hash fonts, assets and dependency locks.
/// - [ ] `CC-146.03` Create immutable revisions under optimistic concurrency.
/// - [ ] `CC-146.04` Keep only derived artifacts evictable.
/// - [ ] `CC-146.05` Archive portable resources without secrets.
///
/// # Required behavior and failure handling
/// Move a multi-file scene with custom fonts to another OS and reopen. Remove a font, confirm the missing-resource message and preserve the good render.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
///
/// Caller commits the source and retry receipt in one transaction, or rolls both back.
pub fn archive_animation_revision(
    ctx: &TaskContext,
    m: &RevisionInputs<'_>,
    store: &Transaction<'_>,
) -> Result<Value, Failure> {
    let sql =
        |_| Failure::Unavailable("Could not write animation archive. Check free space and retry.");
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-146"))
        } else {
            Ok(())
        }
    };
    check()?;
    let project = m.project_id;
    let revision = m
        .expected_head
        .checked_add(1)
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or(Failure::Invalid("Revision overflow"))?;
    let hash = |v: &Value| format!("{:x}", Sha256::digest(v.to_string()));
    let sensitive = |s: &str| {
        let lower = s.to_ascii_lowercase();
        [
            "private key-----",
            "sk-proj-",
            "ghp_",
            "github_pat_",
            "bearer ",
        ]
        .iter()
        .any(|p| lower.contains(p))
            || lower.lines().any(|line| {
                line.split_once("://").is_some_and(|(_, tail)| {
                    tail.split('/')
                        .next()
                        .is_some_and(|part| part.contains('@'))
                }) || [
                    "api_key",
                    "apikey",
                    "password",
                    "access_token",
                    "client_secret",
                ]
                .iter()
                .any(|p| {
                    line.split_once(p).is_some_and(|(_, tail)| {
                        tail.trim_start_matches([' ', '"', '\''])
                            .starts_with(['=', ':'])
                    })
                })
            })
    };
    if project.trim().is_empty()
        || m.name.trim().is_empty()
        || m.entry_id.is_some_and(|id| id.trim().is_empty())
        || m.runtime_pin["dependency_lock_sha256"]
            != format!("{:x}", Sha256::digest(m.dependency_lock))
        || !m.parameters.is_object()
        || sensitive(m.dependency_lock)
        || sensitive(&m.parameters.to_string())
        || sensitive(m.name)
        || sensitive(&m.runtime_pin.to_string())
        || m.entry_id.is_some_and(sensitive)
    {
        return Err(Failure::Invalid(
            "Invalid scene identity, parameters, credentials or dependency lock",
        ));
    }
    store.execute_batch("CREATE TABLE IF NOT EXISTS scene_revision_v1(
 project TEXT NOT NULL, revision INTEGER NOT NULL, digest TEXT NOT NULL, document TEXT NOT NULL,
 PRIMARY KEY(project,revision)) WITHOUT ROWID;
 CREATE TABLE IF NOT EXISTS scene_resource_v1(digest TEXT NOT NULL,part INTEGER NOT NULL,data BLOB NOT NULL,
 PRIMARY KEY(digest,part)) WITHOUT ROWID;").map_err(sql)?;
    let head: i64 = store
        .query_row(
            "SELECT coalesce(max(revision),0) FROM scene_revision_v1 WHERE project=?1",
            [project],
            |r| r.get(0),
        )
        .map_err(sql)?;
    if u64::try_from(head) != Ok(m.expected_head) {
        return Err(Failure::Invalid("REVISION_CONFLICT"));
    }
    let save = |bytes: &[u8]| -> Result<String, Failure> {
        let mut h = Sha256::new();
        for part in bytes.chunks(262144) {
            check()?;
            h.update(part);
        }
        let sha = format!("{:x}", h.finalize());
        let mut stmt = store
            .prepare("INSERT OR IGNORE INTO scene_resource_v1 VALUES(?1,?2,?3)")
            .map_err(sql)?;
        for (n, part) in bytes.chunks(262144).enumerate() {
            check()?;
            if stmt.execute(params![sha, n as i64, part]).map_err(sql)? == 0
                && !store
                    .query_row(
                        "SELECT data=?3 FROM scene_resource_v1 WHERE digest=?1 AND part=?2",
                        params![sha, n as i64, part],
                        |r| r.get::<_, bool>(0),
                    )
                    .map_err(sql)?
            {
                return Err(Failure::Invalid("Damaged archived resource"));
            }
        }
        Ok(sha)
    };
    let mut paths = BTreeSet::new();
    let mut files = Vec::new();
    let mut binary = Vec::new();
    let mut known_scenes = Vec::new();
    let mut parameter_manifest = None;
    for f in &m.files {
        // Logical names never become host paths. Reject ambiguous cross-platform aliases.
        if !f.text
            && matches!(
                f.role,
                "python_source" | "project_config" | "parameter_manifest"
            )
        {
            return Err(Failure::Invalid("Authored files must be UTF-8"));
        }
        let normalized = f.path.nfc().collect::<String>().to_lowercase();
        if f.path.contains(['\\', ':', '<', '>', '"', '|', '?', '*'])
            || f.path.chars().any(char::is_control)
            || normalized.split('/').any(|part| {
                let stem = part.split('.').next().unwrap_or_default().trim_end();
                part.is_empty()
                    || part.ends_with(['.', ' '])
                    || part.starts_with(".env")
                    || part == ".git"
                    || part.ends_with(".pem")
                    || part.ends_with(".key")
                    || matches!(stem, "con" | "prn" | "aux" | "nul")
                    || ["com", "lpt"].iter().any(|p| {
                        stem.strip_prefix(p).is_some_and(|n| {
                            matches!(
                                n,
                                "1" | "2"
                                    | "3"
                                    | "4"
                                    | "5"
                                    | "6"
                                    | "7"
                                    | "8"
                                    | "9"
                                    | "¹"
                                    | "²"
                                    | "³"
                            )
                        })
                    })
            })
            || !paths.insert(normalized)
        {
            return Err(Failure::Invalid("Invalid or duplicate portable file name"));
        }
        let (sha, length) = match f.content {
            SourceContent::Archived(meta) => (
                meta["sha256"]
                    .as_str()
                    .ok_or(Failure::Invalid("Missing source hash"))?
                    .to_owned(),
                meta["byte_length"]
                    .as_u64()
                    .ok_or(Failure::Invalid("Missing source length"))?,
            ),
            SourceContent::Bytes(bytes) => {
                if f.text
                    && sensitive(
                        std::str::from_utf8(bytes)
                            .map_err(|_| Failure::Invalid("Invalid UTF-8"))?,
                    )
                {
                    return Err(Failure::Invalid("Remove credentials before archiving"));
                }
                (save(bytes)?, bytes.len() as u64)
            }
        };
        let id = hash(&json!([project, revision, f.path, sha]));
        if !f.text {
            binary.push(id.clone());
        }
        if f.role == "parameter_manifest" && parameter_manifest.is_none() {
            parameter_manifest = Some(id.clone());
        }
        for class in &f.registered_classes {
            if !f.text || class.trim().is_empty() || sensitive(class) {
                return Err(Failure::Invalid("Invalid registered scene"));
            }
            let scene = hash(&json!([project, revision.to_string(), id, class]));
            known_scenes.push(
                json!({"scene_id":scene,"class_name":class,"module_file_id":id,
                "source_revision":revision.to_string(),"discovery":"registered",
                "runtime_resolution_required":true,"replay_locator_id":null}),
            );
        }
        files.push(json!({"file_id":id,"logical_path":f.path,"sha256":sha,"byte_length":length,"media_type":f.media_type,"role":f.role}));
    }
    for path in &paths {
        if path
            .match_indices('/')
            .any(|(i, _)| paths.contains(&path[..i]))
        {
            return Err(Failure::Invalid("File used as directory"));
        }
    }
    let (bindings, assets) = match &m.resources {
        BoundResources::Inherited(doc) => (doc["asset_bindings"].clone(), doc["assets"].clone()),
        BoundResources::New(resources) => {
            let mut bindings = BTreeMap::new();
            let mut assets = Vec::new();
            for resource in resources {
                let meta = resource.metadata;
                if meta["name"]
                    .as_str()
                    .is_none_or(|n| n.contains(['/', '\\']) || sensitive(n))
                    || sensitive(resource.binding)
                    || resource.binding.trim().is_empty()
                    || bindings
                        .insert(resource.binding, &meta["asset_id"])
                        .is_some()
                    || meta["available"] != true
                    || meta["sha256"] != save(resource.bytes)?
                {
                    return Err(Failure::Invalid("Missing or mismatched asset or font"));
                }
                assets.push(meta);
            }
            (json!(bindings), json!(assets))
        }
    };
    let mut document = json!({"schema":1,"project":project,"revision":revision,"name":m.name,"runtime_pin":m.runtime_pin,
 "lock":m.dependency_lock,"entry_id":m.entry_id,"seed":m.seed,"parameters":m.parameters,"files":files,
 "binary":binary,"asset_bindings":bindings,"assets":assets,"parameter_manifest_id":parameter_manifest});
    if !known_scenes.is_empty() {
        document["known_scenes"] = json!(known_scenes);
    }
    let sha = hash(&document);
    let snapshot = json!({"project_id":project,"revision":revision.to_string(),"source_digest":sha,"runtime_pin":m.runtime_pin,
 "asset_manifest_sha256":hash(&json!([bindings,assets])),"parameter_values_sha256":hash(m.parameters)});
    let inventory = json!({"name":m.name,"snapshot":snapshot,"files":files,"assets":assets,"parameter_manifest_id":parameter_manifest,
 "known_scenes":known_scenes,"source_execution_state":"never_executed"});
    if !crate::cc_148::INVENTORY
        .as_ref()
        .is_ok_and(|schema| schema.is_valid(&inventory))
    {
        return Err(Failure::Invalid("Invalid source inventory"));
    }
    check()?;
    store
        .execute(
            "INSERT INTO scene_revision_v1 VALUES(?1,?2,?3,?4)",
            params![
                project,
                revision as i64,
                sha,
                json!({"document":document,"snapshot":snapshot}).to_string()
            ],
        )
        .map_err(sql)?;
    Ok(inventory)
}
