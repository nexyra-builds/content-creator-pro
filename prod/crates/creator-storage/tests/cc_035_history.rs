//! CC-35.06 / CC-33.02, .05. Reproducible regression required by CC-35:
//! verified relinks retain edits and undo/redo across a fresh database reopen.
//! Run: cargo test --locked --offline -p creator-storage --test cc_035_history

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_storage::{cc_032::save_transactional_snapshot, cc_035::relink_by_digest};
use sha2::{Digest as _, Sha256};

/// CC-35.01, .04–06. Stale/forged edits never displace the committed original.
#[test]
fn verified_locations_survive_restart_and_undo_without_replacing_edits() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let store = directory.path().join("history.ccp");
    let old = directory.path().join("missing.mp4");
    let moved = directory.path().join("moved.mp4");
    let content = b"CC-35 original bytes; names and source IDs are independent";
    std::fs::write(&moved, content).unwrap();
    let rate = Rate {
        numerator: NonZeroU32::new(1_000).unwrap(),
        denominator: NonZeroU32::MIN,
    };
    let time = |ticks| Timestamp { ticks, rate };
    let span = TimeSpan {
        start: time(0),
        end_exclusive: time(1_000),
    };
    let source = MediaSource { display_name: None,
        id: SourceId([0x35; 32]),
        original: FileRecord {
            path: old.clone(),
            sha256: Sha256::digest(content).into(),
            bytes: content.len() as u64,
        },
        streams: vec![StreamDescriptor {
            index: 2,
            device: None,
            codec: "fixture".into(),
            time_base: rate,
            geometry: None,
        }],
        metadata: None,
        sampled_sha256: None,
    };
    let rect = || Rect {
        origin: Point { x: 0., y: 0. },
        width: 640.,
        height: 360.,
    };
    let project = ProjectSnapshot {
        project_id: "3506".into(),
        revision: Revision(0),
        settings: ProjectSettings {
            intent: Default::default(),
            timeline_rate: rate,
            audio_rate: NonZeroU32::new(48_000).unwrap(),
            layouts: vec![LayoutVariant {
                aspect: Rate {
                    numerator: NonZeroU32::new(16).unwrap(),
                    denominator: NonZeroU32::new(9).unwrap(),
                },
                crop: rect(),
                style: FrameStyle {
                    background: Background::Image(source.id),
                    padding: 3.,
                    radius: 4.,
                    blur: 0.,
                    shadow: 0.,
                },
                layers: Vec::new(),
            }],
        },
        media: vec![source.clone()],
        clips: vec![Occurrence {
            id: ClipId(1),
            source: source.id,
            stream: 2,
            original: TimeSpan {
                start: time(10),
                end_exclusive: time(1_010),
            },
            sequence: span,
        }],
        maps: vec![TimeMap {
            clip: ClipId(1),
            segments: vec![TimeSegment {
                sequence: span,
                from: time(10),
                to: time(1_010),
                knots: Vec::new(),
            }],
        }],
        graphics: vec![Overlay {
            id: ClipId(2),
            placement: Region {
                range: span,
                bounds: rect(),
            },
            layer: 3,
            text: Some("Preserved title".into()),
            source: Some(source.id),
            motion: Vec::new(),
        }],
        attachments: vec![Attachment {
            policy: AttachmentPolicy::default(),
            child: ClipId(2),
            parent: Some(ClipId(1)),
            offset: time(0),
        }],
        audio: vec![AudioTrack {
            source: source.id,
            stream: 2,
            scope: span,
            role: AudioRole::Voice,
            gain: GainEnvelope {
                points: vec![(time(0), 0.5)],
            },
            muted: false,
        }],
        dependencies: Vec::new(),
        dependency_versions: Vec::new(),
    };
    let context = |revision| TaskContext {
        project: Some(3506),
        revision: Some(revision),
        ..TaskContext::default()
    };
    let created =
        save_transactional_snapshot(&context(0), ProjectCommand::Create(&project), &store).unwrap();
    assert!(!created.maintenance_pending);
    let preview = relink_by_digest(&context(0), &source, RelinkAction::Locate(&moved)).unwrap();
    assert!(preview.replacement.is_none());
    assert_eq!(preview.state, RelinkState::Matched);
    let verified = relink_by_digest(
        &context(0),
        &source,
        RelinkAction::Verify(&preview.candidates[0]),
    )
    .unwrap();
    let replacement = verified.replacement.unwrap();
    assert!(replacement.id == source.id);
    assert!(replacement.streams == source.streams);
    assert_eq!(source.original.path, old);

    let replacements = [replacement.clone()];
    let scope = Selection::WholeVideo;
    let request = EditRequest {
        expected: Revision(0),
        action: EditAction::Relink(&replacements),
        scope: &scope,
        locked: &[],
        audio_locked: false,
        retention: HistoryRetention::KeepAll,
    };
    let committed =
        save_transactional_snapshot(&context(0), ProjectCommand::Edit(&request), &store).unwrap();
    assert_eq!(committed.project.revision.0, 1);
    assert!(!committed.receipt.inverse_id.is_empty());
    assert!(committed.receipt.invalidated == vec![span]);
    assert!(committed.project.clips == project.clips);
    assert!(committed.project.maps == project.maps);
    assert!(committed.project.graphics == project.graphics);
    assert!(committed.project.attachments == project.attachments);
    assert!(committed.project.audio == project.audio);
    assert!(committed.project.settings == project.settings);
    drop(committed);

    let reopened =
        save_transactional_snapshot(&TaskContext::default(), ProjectCommand::Open, &store).unwrap();
    assert_eq!(reopened.project.media[0].original.path, moved);
    assert!(reopened.project.media[0].sampled_sha256.is_some());
    assert_eq!(reopened.project.revision.0, 1);
    drop(reopened);
    let undo = EditRequest {
        expected: Revision(1),
        action: EditAction::Undo,
        scope: &scope,
        locked: &[],
        audio_locked: false,
        retention: HistoryRetention::KeepAll,
    };
    let restored =
        save_transactional_snapshot(&context(1), ProjectCommand::Edit(&undo), &store).unwrap();
    assert_eq!(restored.project.revision.0, 2);
    assert_eq!(restored.project.media[0].original.path, old);
    assert!(restored.project.media[0].sampled_sha256.is_none());
    assert!(
        restored.project.clips == project.clips && restored.project.graphics == project.graphics
    );
    drop(restored);
    let reopened =
        save_transactional_snapshot(&TaskContext::default(), ProjectCommand::Open, &store).unwrap();
    assert_eq!(reopened.project.revision.0, 2);
    let redo = EditRequest {
        expected: Revision(2),
        action: EditAction::Redo,
        scope: &scope,
        locked: &[],
        audio_locked: false,
        retention: HistoryRetention::KeepAll,
    };
    let redone =
        save_transactional_snapshot(&context(2), ProjectCommand::Edit(&redo), &store).unwrap();
    assert_eq!(redone.project.revision.0, 3);
    assert_eq!(redone.project.media[0].original.path, moved);
    assert!(redone.project.audio == project.audio);

    // CC-35.06. Stale completion, modified content, stream replacement and
    // blocked scope fail atomically. A same-location retry creates no revision.
    assert!(matches!(
        save_transactional_snapshot(&context(0), ProjectCommand::Edit(&request), &store),
        Err(Failure::Invalid(_))
    ));
    for corruption in 0..3 {
        let mut forged = replacement.clone();
        match corruption {
            0 => forged.original.sha256[0] ^= 1,
            1 => forged.streams[0].index += 1,
            _ => forged.id.0[0] ^= 1,
        }
        let values = [forged];
        let edit = EditRequest {
            expected: Revision(3),
            action: EditAction::Relink(&values),
            scope: &scope,
            locked: &[],
            audio_locked: false,
            retention: HistoryRetention::KeepAll,
        };
        assert!(matches!(
            save_transactional_snapshot(&context(3), ProjectCommand::Edit(&edit), &store),
            Err(Failure::Invalid(_))
        ));
    }
    let retry = EditRequest {
        expected: Revision(3),
        action: EditAction::Relink(&replacements),
        scope: &scope,
        locked: &[],
        audio_locked: false,
        retention: HistoryRetention::KeepAll,
    };
    let unchanged =
        save_transactional_snapshot(&context(3), ProjectCommand::Edit(&retry), &store).unwrap();
    assert_eq!(unchanged.project.revision.0, 3);
    assert!(unchanged.receipt.inverse_id.is_empty());
    let db = rusqlite::Connection::open(&store).unwrap();
    assert_eq!(
        db.query_row("SELECT count(*) FROM edit_history", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        3
    );

    // CC-35.06 / CC-33.06. A relinked backdrop must refresh a title-only
    // composition even when no video occurrence or audio lane is present.
    let mut title_only =
        creator_core::cc_030::snapshot_project_v2(&context(0), &project, &project.settings)
            .unwrap();
    title_only.clips.clear();
    title_only.maps.clear();
    title_only.attachments.clear();
    title_only.audio.clear();
    title_only.graphics[0].source = None;
    let refreshed =
        creator_core::cc_033::commit_reversible_edit(&context(0), &title_only, &request, None)
            .unwrap();
    assert!(refreshed.receipt.invalidated == vec![span]);
}

/// CC-35.03 / CC-36.02. Existing v2 document and inverse digests are unchanged
/// when the optional fingerprint and dependency fields are absent.
#[test]
fn preexisting_v2_documents_keep_their_canonical_representation() {
    let directory = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR")).unwrap();
    let store = directory.path().join("old-format.ccp");
    let rate = Rate {
        numerator: NonZeroU32::new(60).unwrap(),
        denominator: NonZeroU32::MIN,
    };
    let project = ProjectSnapshot {
        project_id: "35".into(),
        revision: Revision(0),
        settings: ProjectSettings {
            intent: Default::default(),
            timeline_rate: rate,
            audio_rate: NonZeroU32::new(48_000).unwrap(),
            layouts: Vec::new(),
        },
        media: vec![MediaSource { display_name: None,
            id: SourceId([3; 32]),
            original: FileRecord {
                path: PathBuf::from("old-host/video.mp4"),
                bytes: 17,
                sha256: [3; 32],
            },
            streams: Vec::new(),
            metadata: None,
            sampled_sha256: None,
        }],
        clips: Vec::new(),
        maps: Vec::new(),
        attachments: Vec::new(),
        graphics: Vec::new(),
        audio: Vec::new(),
        dependencies: Vec::new(),
        dependency_versions: Vec::new(),
    };
    save_transactional_snapshot(
        &TaskContext::default(),
        ProjectCommand::Create(&project),
        &store,
    )
    .unwrap();
    let db = rusqlite::Connection::open(&store).unwrap();
    let (before, digest): (String, Vec<u8>) = db
        .query_row("SELECT document,digest FROM revisions", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap();
    let doc: serde_json::Value = serde_json::from_str(&before).unwrap();
    assert!(doc.get("dependencies").is_none());
    assert!(doc.get("dependency_versions").is_none());
    assert!(doc["media"][0].get("sampled_sha256").is_none());
    assert_eq!(
        digest.as_slice(),
        Sha256::digest(before.as_bytes()).as_slice()
    );
    drop(db);
    let reopened =
        save_transactional_snapshot(&TaskContext::default(), ProjectCommand::Open, &store).unwrap();
    assert!(reopened.project.media == project.media);
    assert!(reopened.project.dependencies.is_empty());
    assert!(reopened.project.dependency_versions.is_empty());
    save_transactional_snapshot(
        &TaskContext::default(),
        ProjectCommand::Save(&reopened.project),
        &store,
    )
    .unwrap();
    let db = rusqlite::Connection::open(&store).unwrap();
    let after: String = db
        .query_row("SELECT document FROM revisions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(before, after);
}
