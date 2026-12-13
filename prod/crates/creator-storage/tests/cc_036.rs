//! CC-36.01–06 · Reproducible storage round trips and hostile bundle rejection.
//! Deterministic byte fixtures exercise persistence, not codec/font execution
//! or native cross-platform UI acceptance.

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_storage::{cc_032::save_transactional_snapshot, cc_036::consolidate_portable_project};
use rusqlite::{Connection, params};
use sha2::{Digest as _, Sha256};
use std::{fs, sync::atomic::Ordering};

#[test]
fn cc_036_roundtrip_selected_originals_dependencies_and_rejections() {
    // CC-32 requires a durable local volume; /tmp may be a memory filesystem.
    let root = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let folder = root.path();
    let ctx = TaskContext::default();
    let record = |path: &Path| -> FileRecord {
        let bytes = fs::read(path).unwrap();
        FileRecord {
            path: path.to_owned(),
            sha256: Sha256::digest(&bytes).into(),
            bytes: bytes.len() as u64,
        }
    };
    let write = |name: &str, bytes: &[u8]| -> FileRecord {
        let path = folder.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(&path, bytes).unwrap();
        record(&path)
    };
    let rate = |n, d| Rate {
        numerator: NonZeroU32::new(n).unwrap(),
        denominator: NonZeroU32::new(d).unwrap(),
    };
    let timeline = rate(30_000, 1001);
    let source_clock = rate(90_000, 1);
    let sample_clock = rate(48_000, 1);
    let time = |ticks, rate| Timestamp { ticks, rate };
    let span = |start, end, rate| TimeSpan {
        start: time(start, rate),
        end_exclusive: time(end, rate),
    };
    let bounds = Rect {
        origin: Point { x: 16.0, y: 32.0 },
        width: 1280.0,
        height: 720.0,
    };
    let source_bytes: Vec<u8> = (0..150_123).map(|i| ((i * 37 + 11) % 251) as u8).collect();
    let original = write("inputs/demo.bin", &source_bytes);
    let graphic = write(
        "inputs/background.svg",
        b"<svg xmlns='http://www.w3.org/2000/svg' width='2' height='2'/>",
    );
    let primary = MediaSource { display_name: None,
        id: SourceId([71; 32]),
        original: original.clone(),
        streams: vec![
            StreamDescriptor {
                index: 0,
                device: Some(DeviceChoice::Display("host-display-secret".into())),
                codec: "fixture-video".into(),
                time_base: source_clock,
                geometry: Some(bounds.clone()),
            },
            StreamDescriptor {
                index: 1,
                device: Some(DeviceChoice::Microphone("host-microphone-secret".into())),
                codec: "fixture-audio".into(),
                time_base: sample_clock,
                geometry: None,
            },
        ],
        metadata: Some(MediaMetadata {
            format: "deterministic-fixture".into(),
            duration_ms: 4004,
            width: 1280,
            height: 720,
        }),
        sampled_sha256: Some([19; 32]),
    };
    let background = MediaSource { display_name: None,
        id: SourceId([72; 32]),
        original: graphic.clone(),
        streams: vec![],
        metadata: None,
        sampled_sha256: None,
    };
    let first = Occurrence {
        id: ClipId(1),
        source: primary.id,
        stream: 0,
        original: span(0, 180_180, source_clock),
        sequence: span(0, 60, timeline),
    };
    let second = Occurrence {
        id: ClipId(2),
        source: primary.id,
        stream: 0,
        original: span(0, 180_180, source_clock),
        sequence: span(60, 120, timeline),
    };
    let overlay = Overlay {
        id: ClipId(3),
        placement: Region {
            range: span(1, 119, timeline),
            bounds: bounds.clone(),
        },
        layer: 8,
        text: Some("Caption fixture — exact timing".into()),
        source: Some(background.id),
        motion: vec![MotionCurve {
            keys: vec![(
                Duration::from_millis(501),
                MotionSample {
                    offset: Point { x: 2.0, y: 3.0 },
                    scale: 0.75,
                    opacity: 0.65,
                },
            )],
        }],
    };
    let mut dependencies = Vec::new();
    for (name, kind, bytes) in [
        (
            "subtitles/demo.srt",
            DependencyKind::Subtitle,
            b"1\n00:00:00,100 --> 00:00:01,900\nStorage test.\n".as_slice(),
        ),
        (
            "graphics/title.svg",
            DependencyKind::SourceGraphic,
            b"<svg xmlns='http://www.w3.org/2000/svg'/>".as_slice(),
        ),
        (
            "fonts/fixture.font",
            DependencyKind::Font,
            b"deterministic font bytes; not a rendering fixture".as_slice(),
        ),
        (
            "animation/main.py",
            DependencyKind::AnimationSource,
            b"from .helper import value\nprint(value)\n".as_slice(),
        ),
        (
            "animation/helper.py",
            DependencyKind::AnimationSource,
            b"value = 42\n".as_slice(),
        ),
        (
            "animation/__init__.py",
            DependencyKind::AnimationSource,
            b"".as_slice(),
        ),
    ] {
        let file = write(&format!("inputs/{name}"), bytes);
        dependencies.push(ProjectDependency {
            logical_path: PathBuf::from(name),
            kind,
            credit: Credit {
                work: file.sha256,
                author: "Fixture author".into(),
                license: "CC0-1.0".into(),
                notice: "Storage regression fixture.".into(),
                source: "https://example.com/fixture".into(),
            },
            file,
            redistributable: true,
            version: Some("1.0.0".into()),
        });
    }
    let model = ProjectSnapshot {
        project_id: "360036".into(),
        revision: Revision(17),
        settings: ProjectSettings {
            intent: Default::default(),
            timeline_rate: timeline,
            audio_rate: NonZeroU32::new(48_000).unwrap(),
            layouts: vec![LayoutVariant {
                aspect: rate(16, 9),
                crop: bounds.clone(),
                style: FrameStyle {
                    background: Background::Image(background.id),
                    padding: 16.0,
                    radius: 8.0,
                    blur: 1.0,
                    shadow: 2.0,
                },
                layers: vec![overlay.clone()],
            }],
        },
        media: vec![primary, background],
        clips: vec![first.clone(), second.clone()],
        attachments: vec![Attachment {
            policy: AttachmentPolicy::default(),
            child: overlay.id,
            parent: Some(first.id),
            offset: time(1, timeline),
        }],
        maps: vec![first, second]
            .into_iter()
            .map(|clip| TimeMap {
                clip: clip.id,
                segments: vec![TimeSegment {
                    sequence: clip.sequence,
                    from: clip.original.start,
                    to: clip.original.end_exclusive,
                    knots: vec![],
                }],
            })
            .collect(),
        graphics: vec![overlay],
        audio: vec![AudioTrack {
            source: SourceId([71; 32]),
            stream: 1,
            scope: span(0, 192_192, sample_clock),
            role: AudioRole::Voice,
            gain: GainEnvelope {
                points: vec![
                    (time(0, sample_clock), -6.0),
                    (time(48_048, sample_clock), -2.0),
                ],
            },
            muted: false,
        }],
        dependencies,
        dependency_versions: vec![DependencyVersion {
            name: "fixture-engine".into(),
            version: "1.2.3".into(),
        }],
    };
    let clone_model =
        || creator_core::cc_030::snapshot_project_v2(&ctx, &model, &model.settings).unwrap();
    let ready = |result: Result<PortableResult, Failure>| -> (FileRecord, Option<ProjectUpdate>) {
        match result.unwrap() {
            PortableResult::Ready {
                file,
                project,
                maintenance_pending,
            } => {
                assert!(!maintenance_pending, "fixture directory sync failed");
                (file, project)
            }
            PortableResult::NeedsDependencies(issues) => {
                panic!("unexpected missing dependencies: {issues:?}")
            }
        }
    };
    let open = |bundle: &FileRecord, originals: &[FileRecord], destination: &Path| {
        consolidate_portable_project(
            &ctx,
            PortableCommand::Open { bundle, originals },
            destination,
        )
    };
    let selected: Vec<SourceId> = model.media.iter().map(|s| s.id).collect();
    let bundle_path = folder.join("full.ccpbundle");
    let (bundle, none) = ready(consolidate_portable_project(
        &ctx,
        PortableCommand::Create {
            snapshot: &model,
            selected: &selected,
        },
        &bundle_path,
    ));
    assert!(none.is_none());
    assert!(bundle == record(&bundle_path));

    // CC-36.02–04: all supported project state survives; only host capture
    // devices and physical locations are removed from the portable image.
    let database = Connection::open(&bundle.path).unwrap();
    let document: String = database
        .query_row("SELECT document FROM revisions", [], |r| r.get(0))
        .unwrap();
    assert!(!document.contains(folder.to_str().unwrap()));
    assert!(!document.contains("host-display-secret"));
    assert!(!document.contains("host-microphone-secret"));
    let doc: serde_json::Value = serde_json::from_str(&document).unwrap();
    for item in doc["media"].as_array().unwrap() {
        assert!(
            item["original"]["path"]
                .as_str()
                .unwrap()
                .starts_with("media/")
        );
        assert!(
            item["streams"]
                .as_array()
                .unwrap()
                .iter()
                .all(|s| s["device"].is_null())
        );
    }
    assert_eq!(doc["dependencies"].as_array().unwrap().len(), 6);
    let tables: Vec<String> = database
        .prepare("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        tables,
        vec![
            "bundle_blocks",
            "bundle_info",
            "bundle_manifest",
            "journal",
            "projects",
            "revisions"
        ]
    );
    let revision_count: i64 = database
        .query_row("SELECT count(*) FROM revisions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(revision_count, 1);
    database.close().unwrap();
    let reopened_path = folder.join("reopened.ccp");
    let (opened, project) = ready(open(&bundle, &[], &reopened_path));
    let reopened = project.unwrap().project;
    assert_eq!(reopened.project_id, model.project_id);
    assert_eq!(reopened.revision, model.revision);
    assert!(reopened.settings == model.settings);
    assert!(reopened.clips == model.clips);
    assert!(reopened.maps == model.maps);
    assert!(reopened.attachments == model.attachments);
    assert!(reopened.graphics == model.graphics);
    assert!(reopened.audio == model.audio);
    assert!(reopened.dependency_versions == model.dependency_versions);
    for (actual, expected) in reopened.media.iter().zip(&model.media) {
        assert!(actual.id == expected.id);
        assert!(actual.metadata == expected.metadata);
        assert_eq!(actual.sampled_sha256, expected.sampled_sha256);
        assert_eq!(actual.original.sha256, expected.original.sha256);
        assert!(actual.original == record(&actual.original.path));
        for (new, old) in actual.streams.iter().zip(&expected.streams) {
            assert_eq!(new.index, old.index);
            assert_eq!(new.codec, old.codec);
            assert!(new.time_base == old.time_base);
            assert!(new.geometry == old.geometry);
            assert!(new.device.is_none());
        }
    }
    for (actual, expected) in reopened.dependencies.iter().zip(&model.dependencies) {
        assert_eq!(actual.logical_path, expected.logical_path);
        assert_eq!(actual.kind, expected.kind);
        assert_eq!(actual.version, expected.version);
        assert!(actual.credit == expected.credit);
        assert_eq!(actual.redistributable, expected.redistributable);
        assert!(actual.file == record(&actual.file.path));
        assert!(
            actual
                .file
                .path
                .ends_with(Path::new("dependencies").join(&actual.logical_path))
        );
    }
    let main = &reopened.dependencies[3].file.path;
    assert_eq!(
        fs::read(main.parent().unwrap().join("helper.py")).unwrap(),
        b"value = 42\n"
    );
    assert_eq!(
        fs::metadata(main.parent().unwrap().join("__init__.py"))
            .unwrap()
            .len(),
        0
    );
    let durable = save_transactional_snapshot(&ctx, ProjectCommand::Open, &opened.path).unwrap();
    assert!(durable.project.dependencies == reopened.dependencies);
    assert!(durable.project.settings == model.settings);

    // CC-36.01, .06: omitted originals remain explicit identities. A
    // reauthorized matching file resolves them without changing source IDs.
    for (name, selection, external_count) in [
        ("snapshot", Vec::new(), 2usize),
        ("subset", vec![model.media[0].id], 1usize),
    ] {
        let (partial, _) = ready(consolidate_portable_project(
            &ctx,
            PortableCommand::Create {
                snapshot: &model,
                selected: &selection,
            },
            &folder.join(format!("{name}.ccpbundle")),
        ));
        let output = folder.join(format!("{name}.ccp"));
        match open(&partial, &[], &output).unwrap() {
            PortableResult::NeedsDependencies(issues) => assert_eq!(issues.len(), external_count),
            _ => panic!("missing original must block project switching"),
        }
        assert!(!output.exists());
        let originals: Vec<FileRecord> = model.media.iter().map(|m| m.original.clone()).collect();
        let (_, restored) = ready(open(&partial, &originals, &output));
        let restored = restored.unwrap().project;
        assert!(restored.clips == model.clips);
        assert!(
            restored
                .media
                .iter()
                .zip(&model.media)
                .all(|(a, b)| a.id == b.id)
        );
    }
    let (snapshot, _) = ready(consolidate_portable_project(
        &ctx,
        PortableCommand::Create {
            snapshot: &model,
            selected: &[],
        },
        &folder.join("ambiguous.ccpbundle"),
    ));
    let duplicate = write("inputs/duplicate.bin", &source_bytes);
    let duplicate_output = folder.join("ambiguous.ccp");
    match open(
        &snapshot,
        &[original.clone(), duplicate, graphic.clone()],
        &duplicate_output,
    )
    .unwrap()
    {
        PortableResult::NeedsDependencies(issues) => {
            assert!(issues.iter().any(|s| s.contains("More than one")))
        }
        _ => panic!("ambiguous originals must not publish"),
    }
    assert!(!duplicate_output.exists());

    // CC-36.02, .06: deny incomplete redistribution and missing dependencies
    // before publication; a source URL cannot smuggle local credentials.
    let mut unlicensed = clone_model();
    unlicensed.dependencies[2].redistributable = false;
    let rejected = folder.join("unlicensed.ccpbundle");
    assert!(matches!(
        consolidate_portable_project(
            &ctx,
            PortableCommand::Create {
                snapshot: &unlicensed,
                selected: &selected
            },
            &rejected
        ),
        Ok(PortableResult::NeedsDependencies(_))
    ));
    assert!(!rejected.exists());
    let mut missing = clone_model();
    missing.dependencies[0].file.path = folder.join("absent.srt");
    let rejected = folder.join("missing.ccpbundle");
    assert!(matches!(
        consolidate_portable_project(
            &ctx,
            PortableCommand::Create {
                snapshot: &missing,
                selected: &selected
            },
            &rejected
        ),
        Ok(PortableResult::NeedsDependencies(_))
    ));
    assert!(!rejected.exists());
    for source in [
        "file:///private/home/key",
        "https://name:secret@example.com/font",
        "https://example.com/font?token=secret",
    ] {
        let mut private_source = clone_model();
        private_source.dependencies[0].credit.source = source.into();
        let rejected = folder.join("private-source.ccpbundle");
        assert!(
            consolidate_portable_project(
                &ctx,
                PortableCommand::Create {
                    snapshot: &private_source,
                    selected: &selected
                },
                &rejected
            )
            .is_err()
        );
        assert!(!rejected.exists());
    }

    // CC-36.03, .05: recomputing the outer digest never makes an internally
    // corrupt or path-escaping bundle acceptable.
    let mutate = |name: &str, change: &dyn Fn(&Connection)| -> FileRecord {
        let path = folder.join(format!("{name}.ccpbundle"));
        fs::copy(&bundle.path, &path).unwrap();
        let db = Connection::open(&path).unwrap();
        // Deliberately forge a damaged external file; production import
        // must verify it even when its writer bypassed foreign-key checks.
        db.execute_batch("PRAGMA foreign_keys=OFF;").unwrap();
        change(&db);
        db.close().unwrap();
        record(&path)
    };
    let asset_directories = || -> usize {
        fs::read_dir(folder)
            .unwrap()
            .map(Result::unwrap)
            .filter(|e| e.file_name().to_string_lossy().starts_with("ccp-assets-"))
            .count()
    };
    let reject_open = |bad: &FileRecord, label: &str| {
        let count = asset_directories();
        let path = folder.join(format!("reject-{label}.ccp"));
        assert!(
            open(bad, &[], &path).is_err(),
            "accepted hostile bundle {label}"
        );
        assert!(!path.exists());
        assert_eq!(
            asset_directories(),
            count,
            "failed import retained extracted assets"
        );
    };
    let bad = mutate("broken-block", &|db| {
        db.execute("UPDATE bundle_blocks SET payload=zeroblob(length(payload)) WHERE ordinal=0 AND path=(SELECT path FROM bundle_manifest WHERE path LIKE 'media/%' ORDER BY bytes DESC LIMIT 1)",[]).unwrap();
    });
    reject_open(&bad, "digest");
    let bad = mutate("orphan-block", &|db| {
        db.execute(
            "INSERT INTO bundle_blocks VALUES('media/not-declared',0,X'00')",
            [],
        )
        .unwrap();
    });
    reject_open(&bad, "orphan");
    let bad = mutate("foreign-table", &|db| {
        db.execute_batch("CREATE TABLE credential_cache(secret TEXT); INSERT INTO credential_cache VALUES('private');").unwrap();
    });
    reject_open(&bad, "table");
    let bad = mutate("foreign-trigger", &|db| {
        db.execute_batch("CREATE TRIGGER injected AFTER INSERT ON bundle_info BEGIN DELETE FROM bundle_manifest; END;").unwrap();
    });
    reject_open(&bad, "trigger");
    let bad = mutate("altered-schema", &|db| {
        db.execute_batch("ALTER TABLE bundle_info ADD COLUMN extra TEXT;")
            .unwrap();
    });
    reject_open(&bad, "schema");
    let bad = mutate("bad-block-order", &|db| {
        db.execute("UPDATE bundle_blocks SET ordinal=100000 WHERE ordinal=0 AND path=(SELECT path FROM bundle_manifest WHERE path LIKE 'media/%' LIMIT 1)",[]).unwrap();
    });
    reject_open(&bad, "order");
    let bad = mutate("traversal", &|db| {
        let text: String = db
            .query_row("SELECT document FROM revisions", [], |r| r.get(0))
            .unwrap();
        let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
        let prior = doc["media"][0]["original"]["path"]
            .as_str()
            .unwrap()
            .to_owned();
        doc["media"][0]["original"]["path"] = serde_json::json!("../escaped.bin");
        let text = serde_json::to_string(&doc).unwrap();
        let digest: Digest = Sha256::digest(text.as_bytes()).into();
        db.execute(
            "UPDATE revisions SET document=?1,digest=?2",
            params![text, &digest[..]],
        )
        .unwrap();
        db.execute("UPDATE bundle_info SET document_digest=?1", [&digest[..]])
            .unwrap();
        db.execute(
            "UPDATE bundle_manifest SET path='../escaped.bin' WHERE path=?1",
            [&prior],
        )
        .unwrap();
        db.execute(
            "UPDATE bundle_blocks SET path='../escaped.bin' WHERE path=?1",
            [&prior],
        )
        .unwrap();
    });
    reject_open(&bad, "traversal");
    assert!(!folder.join("escaped.bin").exists());
    let mut wrong = bundle.clone();
    wrong.bytes += 1;
    reject_open(&wrong, "length");
    let mut wrong = bundle.clone();
    wrong.sha256[0] ^= 1;
    reject_open(&wrong, "outer-hash");
    let bytes = fs::read(&bundle.path).unwrap();
    let truncated = write("truncated.ccpbundle", &bytes[..bytes.len() / 2]);
    reject_open(&truncated, "truncated");

    // CC-36.05: neither a retry nor cancellation can replace a live
    // project or leave an extraction behind.
    let original_bundle = record(&bundle.path);
    assert!(
        consolidate_portable_project(
            &ctx,
            PortableCommand::Create {
                snapshot: &model,
                selected: &selected
            },
            &bundle.path
        )
        .is_err()
    );
    assert!(record(&bundle.path) == original_bundle);
    let original_project = record(&reopened_path);
    assert!(open(&bundle, &[], &reopened_path).is_err());
    assert!(record(&reopened_path) == original_project);
    let cancelled = TaskContext::default();
    cancelled.cancelled.store(true, Ordering::Release);
    let cancelled_create = folder.join("cancelled.ccpbundle");
    assert!(matches!(
        consolidate_portable_project(
            &cancelled,
            PortableCommand::Create {
                snapshot: &model,
                selected: &selected
            },
            &cancelled_create
        ),
        Err(Failure::Cancelled("CC-36"))
    ));
    let cancelled_open = folder.join("cancelled.ccp");
    assert!(matches!(
        consolidate_portable_project(
            &cancelled,
            PortableCommand::Open {
                bundle: &bundle,
                originals: &[]
            },
            &cancelled_open
        ),
        Err(Failure::Cancelled("CC-36"))
    ));
    assert!(!cancelled_create.exists() && !cancelled_open.exists());

    #[cfg(unix)]
    {
        use std::os::unix::fs::symlink;
        let link = folder.join("bundle-link.ccpbundle");
        symlink(&bundle.path, &link).unwrap();
        let mut linked = bundle.clone();
        linked.path = link;
        reject_open(&linked, "symlink-input");
        let outside = folder.join("outside");
        fs::create_dir(&outside).unwrap();
        let linked_dir = folder.join("linked-output");
        symlink(&outside, &linked_dir).unwrap();
        assert!(open(&bundle, &[], &linked_dir.join("escape.ccp")).is_err());
        assert!(!outside.join("escape.ccp").exists());
        let linked_dependency = folder.join("dependency-link");
        symlink(&model.dependencies[0].file.path, &linked_dependency).unwrap();
        let mut linked = clone_model();
        linked.dependencies[0].file.path = linked_dependency;
        let output = folder.join("linked-dependency.ccpbundle");
        assert!(matches!(
            consolidate_portable_project(
                &ctx,
                PortableCommand::Create {
                    snapshot: &linked,
                    selected: &selected
                },
                &output
            ),
            Ok(PortableResult::NeedsDependencies(_))
        ));
        assert!(!output.exists());
    }
}
