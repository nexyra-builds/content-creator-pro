//! CC-172 · manim_render — Render a scene with an explicit delivery contract
//! Assignment: planning/tickets/CC-172.md
//! Prerequisites: CC-154, CC-155, CC-171

use crate::cc_154::*;
use creator_contracts::{TaskContext, domain::*};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

/// CC-172 · manim_render — Render a scene with an explicit delivery contract
///
/// Queue an isolated draft/final render from an immutable snapshot. Report requested output FPS and actual native render FPS separately. Do not silently retime, truncate, pad or substitute engines. Require qualified format, alpha and frame-sequence capabilities.
///
/// Produce an isolated render job that preserves the authored timing contract.
///
/// # Implementation checklist
/// - [ ] `CC-172.01` Enforce both JSON schemas at MANIM_TOOLS.json#/tools/10. Reject invalid types, fields and alternatives before any side effect.
/// - [ ] `CC-172.02` Check host authorization and resource scope on each invocation. Required input fields include project_id, revision, scene_id, quality, target, timing_policy, resource_budget_profile_id, idempotency_key.
/// - [ ] `CC-172.03` Freeze the scene, bindings, profile, budget and source fingerprint.
/// - [ ] `CC-172.04` Distinguish native and requested rates with approved conform only.
/// - [ ] `CC-172.05` Handle sequence output using a qualified adapter.
/// - [ ] `CC-172.06` Issue verified output references only after decoding succeeds.
/// - [ ] `CC-172.07` Pinned ManimGL adapters may accept only integer native FPS. Rational delivery requires an explicitly authorized conform policy or an UNSUPPORTED_CAPABILITY error.
/// - [ ] `CC-172.08` Do not interpret ManimGL -s as a frame sequence. It can mean a last-frame still. Do not reinterpret animation-index CLI flags as time/frame ranges. Consult the pinned engine and adapter reference.
/// - [ ] `CC-172.09` Arbitrary authored Python is allowed inside the isolated project runtime. Absence of a template is not an error.
/// - [ ] `CC-172.10` Final output must be decoded/probed for dimensions, frame count, duration, alpha mode, color and content integrity before receiving a passed verification receipt.
/// - [ ] `CC-172.11` Test the successful response and a contract-valid error. Refuse any malformed reply before forwarding it to the caller.
///
/// # Required behavior and failure handling
/// Request unsupported exact fractional FPS, then explicitly conform. Validate all output timestamps, alpha, color and count. A last-frame still cannot satisfy a sequence request.
///
/// # Evidence to close
/// Attach versioned request, response and denial fixtures with secrets removed, schema validation results and a host integration test.
pub(crate) fn manim_render(
    ctx: &TaskContext,
    host: &Host<'_>,
    args: &Value,
    call: &ToolInvocation,
    inventory: &Value,
    doc: &Value,
    caps: &Value,
    start: &mut Option<std::sync::mpsc::Sender<()>>,
) -> Reply {
    use creator_contracts::Failure;
    use rusqlite::OptionalExtension;
    let session = host.session.ok_or(DENIED)?;
    let pin = &doc["runtime_pin"];
    let budget_id = args["resource_budget_profile_id"].as_str().ok_or(INVALID)?;
    let profile = session.profiles.get(budget_id).ok_or(DENIED)?;
    let budget = profile.budget;
    if profile.pin != *pin
        || profile.isolation != caps["isolation_profile_id"]
        || !caps["render_backends"]
            .as_array()
            .is_some_and(|v| v.iter().any(|v| *v == profile.backend))
        || profile.deadline.is_zero()
        || budget.threads == 0
        || budget.ram_bytes == 0
        || budget.scratch_bytes == 0
    {
        return Err((
            "ISOLATION_UNAVAILABLE",
            "Select a qualified isolated runtime and resource profile.",
        ));
    }
    let hash = |v: Value| format!("{:x}", Sha256::digest(v.to_string()));
    let owner = hash(json!([
        host.principal,
        host.project.to_string(),
        host.scope.grant_id
    ]));
    let id = hash(json!([
        owner,
        call.name,
        args["project_id"],
        args["idempotency_key"]
    ]));
    let discover = call.name == "manim_discover_scenes";
    let render = call.name == "manim_render";
    let mut snapshot = inventory["snapshot"].clone();
    let community = pin["engine"] == "manim_community";
    let mut files = BTreeMap::new();
    let mut control = Value::Null;
    let mut size = 0u64;
    let mut paths = BTreeMap::new();
    let mut source_ids = Vec::new();
    for file in doc["files"].as_array().ok_or(CORRUPT)? {
        let path = file["logical_path"].as_str().ok_or(CORRUPT)?;
        if !path.ends_with(".py") && file["role"] != "parameter_manifest" {
            continue;
        }
        let key = file["file_id"].as_str().ok_or(CORRUPT)?;
        if !host.scope.files.iter().any(|f| f.0 == key) {
            return Err(DENIED);
        }
        source_ids.push(key.to_owned());
        size = size
            .checked_add(file["byte_length"].as_u64().ok_or(CORRUPT)?)
            .ok_or(STORAGE)?;
        if size > budget.ram_bytes / 8 {
            return Err(STORAGE);
        }
        let mut text = crate::cc_166::manim_read_files(
            ctx,
            host,
            &json!({"files":[{"file_id":key}],"project_id":args["project_id"],"revision":args["revision"]}),
            Some(file),
        )?;
        let Value::String(content) = text["files"][0]["content"]["text"].take() else {
            return Err(CORRUPT);
        };
        if file["role"] == "parameter_manifest" {
            if !control.is_null() {
                return Err(INVALID);
            }
            control = serde_json::from_str(&content).map_err(|_| INVALID)?;
        } else {
            paths.insert(key, path);
            files.insert(path.to_owned(), content);
        }
    }
    let mut entries = args["entrypoints"].clone();
    let mut key = Value::Null;
    let mut class = Value::Null;
    if !discover {
        let scene = args["scene_id"].as_str().ok_or(INVALID)?;
        let scan = crate::cc_169::manim_list_scenes(ctx, host, args)?;
        if scan["snapshot"] != snapshot {
            return Err(CONFLICT);
        }
        if let Some(found) = scan["scenes"]
            .as_array()
            .ok_or(CORRUPT)?
            .iter()
            .find(|v| v["scene_id"] == scene)
        {
            class = found["class_name"].clone();
            key = class.clone();
            entries = json!([{"kind":"module_exports","file_id":found["module_file_id"],"export_name":class}]);
        } else {
            let stored: String = host
                .archive
                .query_row(
                    "SELECT locator FROM scene_locator_v1 WHERE id=?1 AND owner=?2",
                    rusqlite::params![scene, host.principal],
                    |r| r.get(0),
                )
                .optional()
                .map_err(|_| MISSING)?
                .ok_or(MISSING)?;
            let locator: Value = serde_json::from_str(&stored).map_err(|_| CORRUPT)?;
            if hash(locator.clone()) != scene || locator["snapshot"] != snapshot {
                return Err(CONFLICT);
            }
            key = locator["key"].clone();
            class = locator["class"].clone();
            entries = json!([locator["entry"]]);
        }
    }
    for entry in entries.as_array_mut().ok_or(INVALID)? {
        let path = paths
            .get(entry["file_id"].as_str().ok_or(INVALID)?)
            .ok_or(DENIED)?;
        entry["path"] = json!(path);
    }
    let mut data = json!({"entries":entries,"key":key,"class":class,"community":community,
        "mode":if discover{"discovery"}else if render{"render"}else{"runtime"},
        "scene_configuration":{},"constructor_argument":{},"asset_manifest":doc["asset_bindings"]});
    let values = args.get("parameter_values").unwrap_or(&doc["parameters"]);
    if !discover
        && !control.is_null()
        && control["module"] == entries[0]["path"]
        && control["scene"]["class_name"] == class
    {
        if control["scene"].get("key").is_some_and(|v| *v != key)
            || !doc["files"]
                .as_array()
                .ok_or(CORRUPT)?
                .iter()
                .any(|f| f["logical_path"] == control["module"] && f["sha256"] == control["digest"])
        {
            return Err(CONFLICT);
        }
        let schema = &control["parameter_schema"];
        let mut stack = vec![schema];
        while let Some(v) = stack.pop() {
            if let Some(obj) = v.as_object() {
                for (k, v) in obj {
                    if matches!(k.as_str(), "$id" | "$recursiveRef" | "$dynamicRef")
                        || k == "$ref" && !v.as_str().is_some_and(|s| s.starts_with("#/"))
                    {
                        return Err(INVALID);
                    }
                    stack.push(v);
                }
            } else if let Some(arr) = v.as_array() {
                stack.extend(arr);
            }
        }
        if !jsonschema::draft202012::new(schema)
            .map_err(|_| INVALID)?
            .is_valid(values)
        {
            return Err(INVALID);
        }
        for binding in control["bindings"].as_array().ok_or(INVALID)? {
            if !doc["files"]
                .as_array()
                .ok_or(CORRUPT)?
                .iter()
                .any(|f| f["logical_path"] == binding["path"] && f["sha256"] == binding["digest"])
            {
                return Err(CONFLICT);
            }
            let target = binding["target"].as_str().ok_or(INVALID)?;
            let name = binding["target_name"].as_str().ok_or(INVALID)?;
            if !matches!(
                target,
                "scene_configuration" | "asset_manifest" | "constructor_argument"
            ) || name.starts_with("__")
            {
                return Err(INVALID);
            }
            let value = values
                .pointer(binding["parameter_pointer"].as_str().ok_or(INVALID)?)
                .ok_or(INVALID)?;
            if target == "asset_manifest"
                && !doc["assets"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|x| x["asset_id"] == *value))
            {
                return Err(DENIED);
            }
            data[target][name] = value.clone();
        }
    } else if *values != doc["parameters"] {
        return Err(INVALID);
    }
    snapshot["parameter_values_sha256"] = json!(hash(values.clone()));
    if files.keys().any(|p| {
        matches!(
            p.to_ascii_lowercase().as_str(),
            "_nx_entry.py" | "_nx_request.py"
        )
    }) {
        return Err(CONFLICT);
    }
    // Grant only the resources referenced by the frozen bindings. Names in the
    // worker namespace are content hashes, never project-supplied host paths.
    let mut assets = BTreeMap::new();
    for value in data["asset_manifest"]
        .as_object_mut()
        .ok_or(CORRUPT)?
        .values_mut()
    {
        let asset = doc["assets"]
            .as_array()
            .ok_or(CORRUPT)?
            .iter()
            .find(|a| a["asset_id"] == *value)
            .ok_or(MISSING)?;
        let digest = asset["sha256"].as_str().ok_or(CORRUPT)?;
        let approved = host
            .assets
            .get(value.as_str().ok_or(CORRUPT)?)
            .ok_or(DENIED)?;
        if approved.metadata["sha256"] != digest || approved.content.is_none() {
            return Err(DENIED);
        }
        let bytes = approved.content.ok_or(DENIED)?;
        if !assets.contains_key(digest) {
            size = size.checked_add(bytes.len() as u64).ok_or(STORAGE)?;
            if size > budget.scratch_bytes || size > budget.ram_bytes / 4 {
                return Err(STORAGE);
            }
            if format!("{:x}", Sha256::digest(bytes)) != digest {
                return Err(CORRUPT);
            }
            assets.insert(digest.to_string(), bytes.to_owned());
        }
        *value = json!(digest);
    }
    if files
        .keys()
        .any(|s| s.to_ascii_lowercase().starts_with("_nx_assets/"))
    {
        return Err(CONFLICT);
    }
    files.insert("_nx_request.py".into(), data.to_string());
    files.insert("_nx_entry.py".into(), crate::cc_170::RESOLVER.to_owned());
    let sources = SceneSources {
        resources: Default::default(),
        files,
        active: "_nx_entry.py".into(),
        scene: Some("NexyraScene".into()),
    };
    let mut pass = BrokerPass::Inspect;
    let mut video = VideoProfile {
        width: 320,
        height: 180,
        pixel_aspect: Rate {
            numerator: 1.try_into().unwrap(),
            denominator: 1.try_into().unwrap(),
        },
        fps: Rate {
            numerator: 24.try_into().unwrap(),
            denominator: 1.try_into().unwrap(),
        },
        codec: "qtrle".into(),
        color_space: "bt709".into(),
        alpha_mode: "straight".into(),
    };
    let mut operations = Vec::new();
    let unsupported = (
        "UNSUPPORTED_CAPABILITY",
        "Choose qualified straight alpha, BT.709, square pixels and supported timing.",
    );
    let target = &args["target"];
    let mut frames = 0;
    let mut native = 24;
    if render {
        let format = caps["formats"]
            .as_array()
            .ok_or(CORRUPT)?
            .iter()
            .find(|v| v["format_id"] == target["format_id"] && v["qualification"] == "qualified")
            .ok_or(unsupported)?;
        pass = match format["kind"].as_str() {
            Some("video") if format["codec"] == "qtrle" && format["container"] == "mov" => {
                BrokerPass::Movie
            }
            Some("image_sequence") if format["frame_sequence_method"] == "decode_verified_rgba" => {
                BrokerPass::Sequence
            }
            _ => return Err(unsupported),
        };
        let pixel = if pass == BrokerPass::Sequence {
            "rgba"
        } else {
            "argb"
        };
        if format["alpha_supported"] != true
            || !format["alpha_modes"]
                .as_array()
                .is_some_and(|a| a.contains(&json!("straight")))
            || !format["pixel_formats"]
                .as_array()
                .is_some_and(|a| a.contains(&json!(pixel)))
            || target["transparency"] != "alpha"
            || target["alpha_mode"] != "straight"
            || target["color_profile_id"] != "bt709"
            || target["pixel_aspect_ratio"]["numerator"]
                != target["pixel_aspect_ratio"]["denominator"]
        {
            return Err(unsupported);
        }
        video.width = target["width"]
            .as_u64()
            .filter(|v| *v <= 8192)
            .ok_or(unsupported)? as u32;
        video.height = target["height"]
            .as_u64()
            .filter(|v| *v <= 8192)
            .ok_or(unsupported)? as u32;
        video.fps = serde_json::from_value(target["frame_rate"].clone()).map_err(|_| INVALID)?;
        let n = video.fps.numerator.get();
        let d = video.fps.denominator.get();
        native = (f64::from(n) / f64::from(d)).round() as u32;
        if !(1..=240).contains(&native) {
            return Err(unsupported);
        }
        if d != 1 {
            if args["timing_policy"]["frame_rate"] == "require_native_match" {
                return Err(unsupported);
            }
            operations.push("frame_resample_preserve_duration");
        }
        frames = target["frame_count"].as_u64().ok_or(INVALID)?;
        if frames.checked_mul(u64::from(d)).is_none() || frames > budget.ram_bytes / 4096 {
            return Err(STORAGE);
        }
        match args["timing_policy"]["length"].as_str() {
            Some("trim_end") => operations.push("trim_end"),
            Some("hold_last_frame") => operations.push("hold_last_frame"),
            _ => {}
        }
    }
    let kind = if render {
        "render"
    } else if discover {
        "scene_discovery"
    } else {
        "runtime_validation"
    };
    let job = json!({"job_id":id,"kind":kind,"state":"queued","snapshot":snapshot});
    let mut result = json!({"job":job,"progress":{"stage":"Queued","completed_units":0,"total_units":null,"fraction":null},
        "usage":{"elapsed_seconds":0,"peak_resident_bytes":null,"peak_device_bytes":null,"output_bytes":0,"resource_budget_profile_id":budget_id},
        "discovery":null,"validation":null,"outputs":[],"diagnostics":[],"log_ref":null});
    let accepted = if discover {
        result["discovery"] = json!({"discovery_id":id,"status":"queued","snapshot":snapshot,"job_id":id,"scenes":[],"discovery_complete":false,
            "diagnostics":[],"isolation_profile_id":profile.isolation});
        json!({"job":job,"discovery":result["discovery"],"replayed_idempotent_result":false})
    } else if render {
        json!({"job":job,"accepted_source_digest":snapshot["source_digest"],"replayed_idempotent_result":false,
            "plan":{"requested":target,"native_render_fps":{"numerator":native,"denominator":1},"native_render_dimensions":{"width":video.width,"height":video.height},
                "timing_policy":args["timing_policy"],"conform_operations":operations,"quality":args["quality"],"resource_budget_profile_id":budget_id,
                "runtime_pin":pin,"execution_backend":profile.backend,"isolation_profile_id":profile.isolation}})
    } else {
        result["validation"] = json!({"validation_id":id,"mode":"runtime","status":"queued","snapshot":snapshot,"job_id":id,
            "checks_performed":[],"checks_not_performed":["Visual review","Final delivery"],"diagnostics":[],"isolation_profile_id":profile.isolation});
        result["validation"].clone()
    };
    let mut jobs = session.jobs.lock().map_err(|_| STORAGE)?;
    if let Some(old) = jobs.get(&id) {
        if old.request != call.request_digest {
            return Err(CONFLICT);
        }
        let mut replay = old.accepted.clone();
        if render || discover {
            replay["replayed_idempotent_result"] = json!(true);
        }
        return Ok(replay);
    }
    if let Some(validation) = args["validation_id"].as_str() {
        let previous = jobs
            .get(validation)
            .filter(|j| j.owner == owner && j.scene == args["scene_id"])
            .ok_or(DENIED)?;
        let receipt = previous.result.lock().map_err(|_| STORAGE)?;
        if receipt["job"]["kind"] != "runtime_validation"
            || receipt["job"]["state"] != "succeeded"
            || receipt["validation"]["snapshot"] != snapshot
        {
            return Err(CONFLICT);
        }
    }
    if jobs.values().filter(|j| !j.handle.is_finished()).count() >= session.parallel_jobs {
        return Err(STORAGE);
    }
    let revision = args["revision"]
        .as_str()
        .ok_or(INVALID)?
        .parse()
        .map_err(|_| INVALID)?;
    let request = SceneRequest {
        broker_pass: Some(pass),
        source: AnimationRevision {
            project_id: host.project.to_string(),
            revision: Revision(revision),
        },
        pin: RuntimePin {
            pin_id: if community {
                "manim-0.22.1"
            } else {
                "manimgl-1.7.2"
            }
            .into(),
            version: pin["package_version"].as_str().ok_or(RUNTIME)?.into(),
            engine: if community {
                SceneEngine::ManimCommunity
            } else {
                SceneEngine::ManimGl
            },
            digest: profile.manifest,
        },
        scene_id: "NexyraScene".into(),
        quality: if args["quality"] == "final" {
            SceneQuality::Final
        } else {
            SceneQuality::Draft
        },
        target: video,
        frames,
        budget_profile_id: budget_id.to_owned(),
        timing: TimingPolicy {
            allow_frame_resampling_preserving_duration: args["timing_policy"]["frame_rate"]
                == "allow_frame_resampling_preserve_duration",
            length: match args["timing_policy"]["length"].as_str() {
                Some("trim_end") => LengthPolicy::TrimEnd,
                Some("hold_last_frame") => LengthPolicy::HoldLastFrame,
                _ => LengthPolicy::RequireExact,
            },
        },
    };
    let progress = Arc::new(Mutex::new(SceneProgress {
        segments: vec![],
        workers: 0,
        reused: 0,
        renderer: "",
        live_size: (0, 0, 0),
        copied: None,
        phase: "Queued",
        frames: 0,
        expected: frames,
        started: std::time::Instant::now(),
        line: None,
    }));
    let task = Arc::new(TaskContext {
        project: ctx.project,
        revision: Some(revision),
        job: Some(u128::from_str_radix(&id[..32], 16).map_err(|_| INVALID)?),
        cancelled: false.into(),
    });
    let policy = IsolationPolicy {
        cache: session.cache.clone(),
        cache_bytes: budget.ram_bytes / 8,
        segment: None,
        device: profile.device,
        abort_group: Default::default(),
        progress: progress.clone(),
        inputs: sources.files.keys().cloned().map(SceneFileId).collect(),
        budget,
        deadline: profile.deadline,
    };
    let runtime = profile.runtime.clone();
    let result = Arc::new(Mutex::new(result));
    let report = result.clone();
    let worker = task.clone();
    let args = args.clone();
    let scene = args["scene_id"].clone();
    let (sender, receiver) = std::sync::mpsc::channel();
    let directory = Arc::new(tempfile::tempdir().map_err(|_| STORAGE)?);
    let staging = directory.clone();
    let job_id = id.clone();
    let work = move || {
        let ctx = &*worker;
        let path = staging.path();
        let now = std::time::Instant::now();
        let execute = || -> Reply {
            if receiver.recv().is_err() || ctx.cancelled.load(Ordering::Acquire) {
                return Err(CANCELLED);
            }
            {
                let mut shared = report.lock().map_err(|_| STORAGE)?;
                if ctx.cancelled.load(Ordering::Acquire) {
                    return Err(CANCELLED);
                }
                shared["job"]["state"] = json!("running");
            }
            if !assets.is_empty() {
                let dir = path.join("assets");
                std::fs::create_dir(&dir).map_err(|_| STORAGE)?;
                for (digest, bytes) in &assets {
                    if ctx.cancelled.load(Ordering::Acquire) {
                        return Err(CANCELLED);
                    }
                    std::fs::write(dir.join(digest), bytes).map_err(|_| STORAGE)?;
                }
            }
            let failure = |e: Failure| match e {
                Failure::Cancelled(_) => CANCELLED,
                Failure::Unavailable(msg) if msg.contains("ISOLATION_UNAVAILABLE") => (
                    "ISOLATION_UNAVAILABLE",
                    "The isolated worker is unavailable.",
                ),
                Failure::Unavailable(_) => (
                    "RUNTIME_UNAVAILABLE",
                    "Check runtime installation, resource limits and available disk space.",
                ),
                _ => (
                    "VALIDATION_FAILED",
                    "Check engine, entrypoint, bindings, scene timing and replay key.",
                ),
            };
            let raw = creator_animation_api::cc_152::render_pinned_manimgl(
                ctx, &request, &policy, &sources, &runtime, path,
            )
            .map_err(failure)?;
            if !render {
                let bytes = std::fs::read(&raw.media.path).map_err(|_| STORAGE)?;
                let rows: Value = serde_json::from_slice(&bytes).map_err(|_| CORRUPT)?;
                let discovered =
                    crate::cc_170::manim_discover_scenes(ctx, &snapshot, &entries, &rows)?;
                if !discover
                    && (rows.as_array().is_none_or(|a| a.len() != 1)
                        || rows[0]["key"] != key
                        || rows[0]["class"] != class)
                {
                    return Err(CONFLICT);
                }
                return Ok(discovered);
            }
            let (verified, count, stride, w, h) =
                creator_animation_api::cc_155::verify_scene_output(
                    ctx, &request, &raw, &policy, path,
                )
                .map_err(failure)?;
            let rate = request.target.fps;
            if frames != count || stride != 1 {
                return Err(CORRUPT);
            }
            let mut contents = Vec::new();
            let mut lengths = Vec::new();
            let mut frame_hashes = Vec::new();
            let mut total = 0u64;
            for name in ["scene.mov", "preview.rgba"] {
                use std::io::Read;
                let mut file = std::fs::File::open(path.join(name)).map_err(|_| STORAGE)?;
                let length = file.metadata().map_err(|_| STORAGE)?.len();
                lengths.push(length);
                total = total.checked_add(length).ok_or(STORAGE)?;
                if total > budget.scratch_bytes
                    || name == "preview.rgba"
                        && Some(length) != count.checked_mul(4 * u64::from(w) * u64::from(h))
                {
                    return Err(STORAGE);
                }
                let mut sha = Sha256::new();
                // Index each decoded frame once. Preview reads only the requested
                // byte ranges and checks their hashes, including on long renders.
                let frame_bytes = 4 * w as usize * h as usize;
                let bank = name == "preview.rgba";
                let mut block = vec![0; if bank { frame_bytes } else { 262144 }];
                loop {
                    if ctx.cancelled.load(Ordering::Acquire) {
                        return Err(CANCELLED);
                    }
                    if bank {
                        if frame_hashes.len() as u64 == count {
                            break;
                        }
                        file.read_exact(&mut block).map_err(|_| CORRUPT)?;
                        frame_hashes.push(format!("{:x}", Sha256::digest(&block)));
                        sha.update(&block);
                    } else {
                        let n = file.read(&mut block).map_err(|_| STORAGE)?;
                        if n == 0 {
                            break;
                        }
                        sha.update(&block[..n]);
                    }
                }
                let digest = sha.finalize();
                if name == "scene.mov" && digest[..] != verified.output_digest {
                    return Err(CORRUPT);
                }
                contents.push(format!("{digest:x}"));
            }
            let manifest = hash(json!([contents, w, h, count, pass == BrokerPass::Sequence]));
            let verification = hash(json!([
                verified.verification_id,
                snapshot,
                manifest,
                job_id
            ]));
            Ok(
                json!({"frames":frame_hashes,"contents":contents,"lengths":lengths,"bytes":total,"width":w,"height":h,"output":{
                "output_id":job_id,"verification_id":verification,"verification_status":"passed","snapshot":snapshot,"scene_id":args["scene_id"],
                "quality":args["quality"],"artifact_kind":if pass==BrokerPass::Sequence{"image_sequence"}else{"video"},
                "artifact_manifest_sha256":manifest,"width":request.target.width,"height":request.target.height,"frame_rate":rate,"frame_count":count,
                "duration":{"numerator":count*u64::from(rate.denominator.get()),"denominator":rate.numerator.get()},
                "pixel_format":if pass==BrokerPass::Sequence{"rgba"}else{"argb"},"alpha_present":true,"alpha_mode":"straight","color_profile_id":"bt709",
                "native_render_fps":{"numerator":native,"denominator":1},"conform_operations":operations,
                "checks":["Decoded frame count and timestamps","Dimensions, alpha channel and BT.709 target","Content digests"],
                "diagnostics":[],"visual_review_state":"not_reviewed"}}),
            )
        };
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(execute)).unwrap_or(Err(CORRUPT));
        if let Ok(mut state) = report.lock() {
            state["usage"]["elapsed_seconds"] = json!(now.elapsed().as_secs_f64());
            let status = if ctx.cancelled.load(Ordering::Acquire) {
                "cancelled"
            } else if let Err((code, message)) = outcome {
                state["diagnostics"] = json!([{"severity":"error","code":code,"message":message,"file_id":null,"line":null,"column":null,"details_ref":null}]);
                "failed"
            } else {
                "succeeded"
            };
            if status == "succeeded"
                && let Ok(payload) = outcome
            {
                if render {
                    state["outputs"] = json!([payload["output"]]);
                    state["usage"]["output_bytes"] = payload["bytes"].clone();
                } else if discover {
                    state["discovery"]["scenes"] = payload["scenes"].clone();
                    state["discovery"]["discovery_complete"] = json!(true);
                } else {
                    state["validation"]["checks_performed"] = json!([
                        "Isolated import, scene resolution and construction with bound values"
                    ]);
                }
                state["private"] = payload;
            }
            for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
                if status == "succeeded"
                    && render
                    && matches!(
                        entry.file_name().to_str(),
                        Some("scene.mov" | "preview.rgba")
                    )
                {
                    continue;
                }
                if entry.path().is_dir() {
                    let _ = std::fs::remove_dir_all(entry.path());
                } else {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
            state["job"]["state"] = json!(status);
        }
    };
    let handle = std::thread::Builder::new()
        .name("scene-broker".into())
        .spawn(work)
        .map_err(|_| STORAGE)?;
    *start = Some(sender);
    jobs.insert(
        id,
        Job {
            owner,
            source_ids,
            scene,
            request: call.request_digest,
            accepted: accepted.clone(),
            task,
            result,
            progress,
            handle,
            directory,
            cancels: Default::default(),
        },
    );
    Ok(accepted)
}
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, atomic::Ordering},
};
/// A host-qualified native pack and a scheduler reservation. Never deserialized from tool data.
pub struct Profile {
    pub pin: Value,
    pub manifest: Digest,
    pub runtime: std::path::PathBuf,
    pub backend: String,
    pub isolation: String,
    pub budget: ResourceBudget,
    pub deadline: std::time::Duration,
    pub device: Option<u32>,
}
#[derive(Default)]
pub struct Session {
    /// Complete host timeline clip descriptors when first opening an archive.
    pub timeline: Option<Value>,
    pub profiles: BTreeMap<String, Profile>,
    pub parallel_jobs: usize,
    pub cache: SceneCache,
    pub vision: bool,
    pub share_images: bool,
    pub require_review: bool,
    pub reviewed: std::collections::BTreeSet<String>,
    pub jobs: Mutex<BTreeMap<String, Job>>,
}
pub struct Job {
    pub(crate) owner: String,
    pub(crate) source_ids: Vec<String>,
    pub(crate) scene: Value,
    pub(crate) request: Digest,
    pub(crate) accepted: Value,
    pub(crate) task: Arc<TaskContext>,
    pub(crate) result: Arc<Mutex<Value>>,
    pub(crate) progress: Arc<Mutex<SceneProgress>>,
    pub(crate) handle: std::thread::JoinHandle<()>,
    pub(crate) directory: Arc<tempfile::TempDir>,
    pub(crate) cancels: BTreeMap<String, (Digest, Value)>,
}
