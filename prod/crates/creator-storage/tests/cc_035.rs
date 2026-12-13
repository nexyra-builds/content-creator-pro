//! CC-35 · Reproducible relink acceptance and failure fixtures.
//! Build the existing metadata worker first: cargo build -p creator-render --locked.
//! Run: cargo test -p creator-storage --test cc_035 --locked.

use creator_contracts::{Failure, TaskContext, domain::*};
use creator_storage::cc_035::relink_by_digest;
use sha2::{Digest as _, Sha256};
use std::{fs, sync::atomic::Ordering};

/// CC-35.01–06. Same names and sampled matches must not replace source identity.
#[test]
fn cc_35_preview_and_reverification_preserve_originals() {
    let temp = tempfile::tempdir().unwrap();
    let original_path = temp.path().join("original/demo.mp4");
    let bytes = vec![b'A'; 1024 * 1024];
    let digest: Digest = Sha256::digest(&bytes).into();
    // Independently generated fixture fingerprint for the documented v1
    // first/middle/last windows, including the length and offset prefixes.
    let sample = [
        189, 34, 48, 164, 183, 64, 105, 252, 99, 252, 243, 6, 190, 108, 181, 103, 58, 118, 241,
        199, 166, 103, 165, 42, 211, 1, 74, 211, 127, 69, 145, 76,
    ];
    let source = MediaSource { display_name: None,
        // The content hash must not replace an independently assigned source ID.
        id: SourceId([91; 32]),
        original: FileRecord {
            path: original_path.clone(),
            sha256: digest,
            bytes: bytes.len() as u64,
        },
        streams: vec![StreamDescriptor {
            index: 7,
            device: None,
            codec: "fixture".into(),
            time_base: Rate {
                numerator: NonZeroU32::new(90_000).unwrap(),
                denominator: NonZeroU32::new(1).unwrap(),
            },
            geometry: None,
        }],
        metadata: None,
        sampled_sha256: Some(sample),
    };
    let ctx = TaskContext::default();
    assert_eq!(
        relink_by_digest(&ctx, &source, RelinkAction::Inspect)
            .unwrap()
            .state,
        RelinkState::Missing
    );
    fs::create_dir_all(original_path.parent().unwrap()).unwrap();
    fs::write(&original_path, &bytes).unwrap();
    assert_eq!(
        relink_by_digest(&ctx, &source, RelinkAction::Inspect)
            .unwrap()
            .state,
        RelinkState::Ready
    );
    fs::write(&original_path, b"truncated").unwrap();
    assert_eq!(
        relink_by_digest(&ctx, &source, RelinkAction::Inspect)
            .unwrap()
            .state,
        RelinkState::Changed
    );
    fs::remove_file(&original_path).unwrap();

    let search = temp.path().join("moved");
    let correct = search.join("good/demo.mp4");
    let lookalike = search.join("bad/demo.mp4");
    fs::create_dir_all(correct.parent().unwrap()).unwrap();
    fs::create_dir_all(lookalike.parent().unwrap()).unwrap();
    fs::write(&correct, &bytes).unwrap();
    let mut altered = bytes.clone();
    // This byte lies outside all three fingerprint windows. Only the full
    // SHA-256 comparison can distinguish it from the original.
    altered[128 * 1024] = b'B';
    fs::write(&lookalike, &altered).unwrap();
    let rejected = relink_by_digest(&ctx, &source, RelinkAction::Locate(&lookalike)).unwrap();
    assert_eq!(rejected.state, RelinkState::Changed);
    assert!(rejected.candidates.is_empty());
    assert!(rejected.replacement.is_none());
    assert!(
        rejected
            .notices
            .iter()
            .any(|s| s.contains("full digest differs"))
    );

    let preview = relink_by_digest(&ctx, &source, RelinkAction::Folder(&search)).unwrap();
    assert_eq!(preview.state, RelinkState::Matched);
    assert_eq!(preview.candidates.len(), 1);
    assert!(preview.replacement.is_none());
    let candidate = &preview.candidates[0];
    assert!(candidate.verified);
    assert!(candidate.original_id == source.id);
    assert!(candidate.file.path == correct.canonicalize().unwrap());
    assert_eq!(candidate.file.sha256, digest);
    assert_eq!(candidate.sampled_sha256, sample);
    assert!(source.original.path == original_path);
    assert!(!original_path.exists());

    let confirmed = relink_by_digest(&ctx, &source, RelinkAction::Verify(candidate)).unwrap();
    let replacement = confirmed.replacement.unwrap();
    assert!(replacement.id == source.id);
    assert!(replacement.streams == source.streams);
    assert!(replacement.metadata == source.metadata);
    assert_eq!(replacement.original.sha256, source.original.sha256);
    assert_eq!(replacement.original.bytes, source.original.bytes);
    assert!(replacement.original.path == correct.canonicalize().unwrap());
    assert!(source.original.path == original_path);

    // A verified preview is not a reusable authorization for changed bytes.
    fs::write(&correct, &altered).unwrap();
    let changed = relink_by_digest(&ctx, &source, RelinkAction::Verify(candidate)).unwrap();
    assert_eq!(changed.state, RelinkState::Changed);
    assert!(changed.replacement.is_none());
    fs::remove_file(&correct).unwrap();
    let removed = relink_by_digest(&ctx, &source, RelinkAction::Verify(candidate)).unwrap();
    assert_eq!(removed.state, RelinkState::Inaccessible);
    assert!(removed.replacement.is_none());
    let mut forged = candidate.clone();
    forged.original_id = SourceId([99; 32]);
    assert!(matches!(
        relink_by_digest(&ctx, &source, RelinkAction::Verify(&forged)),
        Err(Failure::Invalid("CC-35"))
    ));
    ctx.cancelled.store(true, Ordering::Release);
    assert!(matches!(
        relink_by_digest(&ctx, &source, RelinkAction::Folder(&search)),
        Err(Failure::Cancelled("CC-35"))
    ));
    assert!(source.original.path == original_path);
}

/// CC-35.02, .05. Matching copies remain explicit choices, including nested folders.
#[test]
fn cc_35_ambiguous_copies_and_unsafe_links_do_not_auto_reassign() {
    let temp = tempfile::tempdir().unwrap();
    let search = temp.path().join("selected");
    fs::create_dir(&search).unwrap();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let bytes = b"CC-35 content-identical originals";
    let external = outside.join("same-name.mp4");
    fs::write(&external, bytes).unwrap();
    let source = MediaSource { display_name: None,
        id: SourceId([17; 32]),
        original: FileRecord {
            path: temp.path().join("C-drive/old/same-name.mp4"),
            sha256: Sha256::digest(bytes).into(),
            bytes: bytes.len() as u64,
        },
        streams: Vec::new(),
        metadata: None,
        // Existing v2 projects without a hint still get full-digest verification.
        sampled_sha256: None,
    };
    let ctx = TaskContext::default();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&outside, search.join("linked-folder")).unwrap();
        std::os::unix::fs::symlink(&external, search.join("linked-file.mp4")).unwrap();
    }
    let empty = relink_by_digest(&ctx, &source, RelinkAction::Folder(&search)).unwrap();
    assert_eq!(empty.state, RelinkState::Missing);
    assert!(empty.candidates.is_empty());
    assert!(empty.replacement.is_none());
    #[cfg(unix)]
    assert!(empty.notices.iter().any(|s| s.contains("symbolic link")));

    let a = search.join("a/same-name.mp4");
    let b = search.join("b/same-name.mp4");
    fs::create_dir(a.parent().unwrap()).unwrap();
    fs::create_dir(b.parent().unwrap()).unwrap();
    fs::write(&a, bytes).unwrap();
    fs::write(&b, bytes).unwrap();
    let preview = relink_by_digest(&ctx, &source, RelinkAction::Folder(&search)).unwrap();
    assert_eq!(preview.state, RelinkState::Ambiguous);
    assert_eq!(preview.candidates.len(), 2);
    assert!(preview.replacement.is_none());
    assert!(preview.candidates[0].file.path < preview.candidates[1].file.path);
    assert!(preview.candidates.iter().all(|v| v.verified));
    let selected = relink_by_digest(&ctx, &source, RelinkAction::Verify(&preview.candidates[1]))
        .unwrap()
        .replacement
        .unwrap();
    assert!(selected.original.path == b.canonicalize().unwrap());
    assert!(source.original.path != selected.original.path);
    assert!(selected.id == source.id);
    assert!(selected.sampled_sha256.is_some());
}

/// CC-35.03–04. Actual MP4 dimensions/duration are checked in the isolated worker.
#[test]
fn cc_35_real_media_metadata_prefilters_before_reassignment() {
    let test_exe = std::env::current_exe().unwrap();
    let test_dir = test_exe.parent().unwrap();
    let name = format!("creator-render{}", std::env::consts::EXE_SUFFIX);
    let built = test_dir
        .ancestors()
        .skip(1)
        .map(|dir| dir.join(&name))
        .find(|path| path.is_file())
        .expect("CC-35 metadata fixture needs: cargo build -p creator-render --locked");
    let sibling = test_dir.join(&name);
    if !sibling.is_file() {
        let worker = tempfile::NamedTempFile::new_in(test_dir).unwrap();
        fs::copy(&built, worker.path()).unwrap();
        if let Err(error) = worker.persist_noclobber(&sibling) {
            assert!(
                sibling.is_file(),
                "Cannot prepare metadata worker: {}",
                error.error
            );
        }
    }
    assert_eq!(
        Sha256::digest(fs::read(&built).unwrap()),
        Sha256::digest(fs::read(&sibling).unwrap()),
        "The metadata worker beside the tests is stale; rebuild/copy creator-render before rerunning."
    );
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/media/hd.mp4")
        .canonicalize()
        .unwrap();
    let info = creator_probe::inspect(&fixture).unwrap();
    let bytes = fs::read(&fixture).unwrap();
    let temp = tempfile::tempdir().unwrap();
    // The probe must use the container, independent of a misleading extension.
    let relocated = temp.path().join("renamed.media");
    fs::write(&relocated, &bytes).unwrap();
    let metadata = MediaMetadata {
        format: info.format,
        duration_ms: info.duration_ms,
        width: info.width,
        height: info.height,
    };
    let mut source = MediaSource { display_name: None,
        id: SourceId(Sha256::digest(&bytes).into()),
        original: FileRecord {
            path: PathBuf::from("C:\\old-project\\demo.mp4"),
            sha256: Sha256::digest(&bytes).into(),
            bytes: bytes.len() as u64,
        },
        streams: vec![StreamDescriptor {
            index: 0,
            device: None,
            codec: "h264".into(),
            time_base: Rate {
                numerator: NonZeroU32::new(60).unwrap(),
                denominator: NonZeroU32::new(1).unwrap(),
            },
            geometry: Some(Rect {
                origin: Point { x: 0.0, y: 0.0 },
                width: info.width as f32,
                height: info.height as f32,
            }),
        }],
        metadata: Some(metadata.clone()),
        sampled_sha256: None,
    };
    let ctx = TaskContext::default();
    let preview = relink_by_digest(&ctx, &source, RelinkAction::Locate(&relocated)).unwrap();
    assert_eq!(preview.state, RelinkState::Matched);
    assert!(preview.replacement.is_none());
    assert!(preview.candidates[0].metadata.as_ref() == Some(&metadata));
    assert!(
        relink_by_digest(&ctx, &source, RelinkAction::Verify(&preview.candidates[0]))
            .unwrap()
            .replacement
            .is_some()
    );
    source.metadata.as_mut().unwrap().duration_ms += 1;
    let mismatch = relink_by_digest(&ctx, &source, RelinkAction::Locate(&relocated)).unwrap();
    assert_eq!(mismatch.state, RelinkState::Changed);
    assert!(mismatch.candidates.is_empty());
    assert!(
        mismatch
            .notices
            .iter()
            .any(|s| s.contains("stream metadata differs"))
    );
}
