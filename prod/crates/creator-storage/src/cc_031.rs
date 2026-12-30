//! CC-31 · Migrate v1 projects without altering the originals
//! Assignment: planning/tickets/CC-31.md
//! Prerequisites: CC-30

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-31.03. The first pass has no authority to resolve media or save.
pub enum Migration {
    Review(Vec<String>),
    Created(Box<ProjectUpdate>),
}

/// CC-31 · Migrate v1 projects without altering the originals
///
/// Import legacy floating times and incomplete browser-owned settings into a separate, validated v2 copy.
///
/// People can open old projects, see uncertain settings and retain manually typed captions.
///
/// # Implementation checklist
/// - [ ] `CC-31.01` Read existing v1 fixtures without writing to their path.
/// - [ ] `CC-31.02` Convert times with documented assumptions.
/// - [ ] `CC-31.03` Ask once before adopting uncertain legacy browser defaults.
/// - [ ] `CC-31.04` Retain manual cues and flag partial untimed cuts for alignment or correction.
/// - [ ] `CC-31.05` Validate the new document before adopting it.
/// - [ ] `CC-31.06` Leave the open project intact on cancellation or failure.
///
/// # Required behavior and failure handling
/// Load an old project with an empty word list, make a partial sentence cut and inspect its reconciliation warning. Cancel another migration and compare original hashes.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn migrate_legacy_copy(
    ctx: &TaskContext,
    original: &FileRecord,
    destination: &Path,
    approved_digest: Option<Digest>,
    mut resolve: impl FnMut(&str) -> Result<(MediaSource, Vec<StreamInfo>), Failure>,
) -> Result<Migration, Failure> {
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::collections::BTreeMap;
    use std::hash::{BuildHasher, RandomState};
    use std::{collections::BTreeSet, fs, io::Read, sync::atomic::Ordering};

    const INVALID: Failure = Failure::Invalid("CC-31");
    const UNAVAILABLE: Failure = Failure::Unavailable("CC-31");
    const EPSILON: f64 = 0.000_001; // v1 Project::validate tolerance in seconds.
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-31"))
        } else {
            Ok(())
        }
    };
    check()?;

    // CC-31.01, .06. Validate the document before requesting originals.
    // A sourcePath in JSON never grants access to a file.
    let name = destination.file_name().ok_or(INVALID)?;
    let directory = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
        .canonicalize()
        .map_err(|_| UNAVAILABLE)?;
    let destination = directory.join(name);
    let vacant = || {
        for suffix in ["", "-journal", "-wal", "-shm"] {
            let mut file = name.to_os_string();
            file.push(suffix);
            match fs::symlink_metadata(directory.join(file)) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Ok(_) => return Err(INVALID),
                Err(_) => return Err(UNAVAILABLE),
            }
        }
        Ok(())
    };
    vacant()?;
    let meta = fs::symlink_metadata(&original.path).map_err(|_| UNAVAILABLE)?;
    if !meta.is_file() || meta.len() != original.bytes || original.bytes == 0 {
        return Err(INVALID);
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let mut source = options.open(&original.path).map_err(|_| UNAVAILABLE)?;
    if !source
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() == original.bytes)
    {
        return Err(INVALID);
    }
    let mut bytes = Vec::new();
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 64 * 1024];
    loop {
        check()?;
        let n = source.read(&mut buffer).map_err(|_| UNAVAILABLE)?;
        if n == 0 {
            break;
        }
        if (bytes.len() as u64)
            .checked_add(n as u64)
            .is_none_or(|len| len > original.bytes)
        {
            return Err(INVALID);
        }
        bytes.try_reserve(n).map_err(|_| UNAVAILABLE)?;
        bytes.extend_from_slice(&buffer[..n]);
        hasher.update(&buffer[..n]);
    }
    let digest: [u8; 32] = hasher.finalize().into();

    if bytes.len() as u64 != original.bytes || digest != original.sha256 {
        return Err(INVALID);
    }
    let project: Value = serde_json::from_slice(&bytes).map_err(|_| INVALID)?;
    if !project["name"].is_string()
        || project
            .get("schemaVersion")
            .is_some_and(|v| v.as_u64() != Some(1))
        || project.get("id").is_some_and(|v| !v.is_string())
    {
        return Err(INVALID);
    }

    // CC-31.02. Match the legacy exporter’s nine fractional decimal places.
    // Parse the formatted decimal as integer nanoseconds so an overflowing
    // float-to-integer cast can never saturate into a valid edit position.
    let ticks = |seconds: f64| -> Result<i64, Failure> {
        if !seconds.is_finite() || seconds < 0.0 {
            return Err(INVALID);
        }
        format!("{seconds:.9}")
            .replace('.', "")
            .parse()
            .map_err(|_| INVALID)
    };
    let interval = |start: f64, end: f64| {
        let (a, b) = (ticks(start)?, ticks(end)?);
        if b <= a {
            return Err(INVALID);
        }
        Ok([a, b])
    };
    let number = |item: &Value, key: &str, default: Option<f64>| {
        let v = match item.get(key) {
            Some(value) => value.as_f64(),
            None => default,
        };
        v.filter(|v| v.is_finite() && *v >= 0.0).ok_or(INVALID)
    };
    let mut ids = BTreeSet::new();
    let mut primary = Vec::new();
    let mut timing = serde_json::Map::new();
    let mut unaligned = 0;
    let mut paths = BTreeSet::new();
    for kind in ["clips", "audio", "overlays", "captions"] {
        let items: &[Value] = match project.get(kind) {
            Some(Value::Array(items)) => items,
            None => &[],
            _ => return Err(INVALID),
        };
        let mut records = Vec::with_capacity(items.len());
        for item in items {
            check()?;
            // V1 auto-assigns missing IDs at load. Keep missing IDs distinct
            // by array and ordinal in the review, never by caption text.
            if let Some(id) = item.get("id") {
                let id = id.as_str().filter(|s| !s.is_empty()).ok_or(INVALID)?;
                if !ids.insert(id) {
                    return Err(INVALID);
                }
            }
            let start = number(item, "start", None)?;
            if matches!(kind, "clips" | "audio") {
                if !item["name"].is_string()
                    || item["sourcePath"].as_str().is_none_or(str::is_empty)
                {
                    return Err(INVALID);
                }
                paths.insert(item["sourcePath"].as_str().ok_or(INVALID)?);
                let from = number(item, "sourceIn", None)?;
                let to = number(item, "sourceOut", None)?;
                let speed = number(item, "speed", Some(1.0))?;
                if speed == 0.0 {
                    return Err(INVALID);
                }
                let end = start + (to - from) / speed;
                let mut record = json!({
                    "source": interval(from, to)?,
                    "sequence": interval(start, end)?
                });
                if !item["sourceDuration"].is_null() {
                    let duration = number(item, "sourceDuration", None)?;
                    if duration <= 0.0 || to > duration + EPSILON {
                        return Err(INVALID);
                    }
                    record["sourceDuration"] = json!(ticks(duration)?);
                }
                if kind == "clips" {
                    number(item, "volume", Some(1.0))?;
                    if item.get("hasAudio").is_some_and(|v| !v.is_boolean()) {
                        return Err(INVALID);
                    }
                    primary.push((start, end));
                } else {
                    number(item, "volume", Some(0.25))?;
                    if item
                        .get("role")
                        .is_some_and(|r| !matches!(r.as_str(), Some("voice" | "music" | "effect")))
                    {
                        return Err(INVALID);
                    }
                    record["fadeIn"] = json!(ticks(number(item, "fadeIn", Some(0.0))?)?);
                    record["fadeOut"] = json!(ticks(number(item, "fadeOut", Some(0.0))?)?);
                }
                records.push(record);
                continue;
            }
            if !item["text"].is_string() {
                return Err(INVALID);
            }
            let end = number(item, "end", None)?;
            let mut record = json!({"sequence":interval(start,end)?});
            if kind == "overlays" {
                if number(item, "x", None)? > 1.0
                    || number(item, "y", None)? > 1.0
                    || number(item, "fontSize", Some(48.0))? == 0.0
                {
                    return Err(INVALID);
                }
                if let Some(value) = item.get("color") {
                    let hex = value
                        .as_str()
                        .and_then(|s| s.strip_prefix('#'))
                        .ok_or(INVALID)?;
                    if hex.len() != 6 || !hex.bytes().all(|c| c.is_ascii_hexdigit()) {
                        return Err(INVALID);
                    }
                }
                for key in ["enter", "exit"] {
                    if item.get(key).is_some_and(|a| {
                        !matches!(
                            a.as_str(),
                            Some(
                                "none"
                                    | "fade"
                                    | "pop"
                                    | "slideLeft"
                                    | "slideRight"
                                    | "slideUp"
                                    | "slideDown"
                            )
                        )
                    }) {
                        return Err(INVALID);
                    }
                }
                record["transitionSeconds"] =
                    json!(ticks(number(item, "transitionSeconds", Some(0.4))?)?);
            } else {
                // CC-31.04. A v1 file records no cut history. Keep all text
                // byte-for-byte and flag untimed cues for alignment if cut.
                let words: &[Value] = match item.get("words") {
                    Some(Value::Array(words)) => words,
                    None => &[],
                    _ => return Err(INVALID),
                };
                if words.is_empty() {
                    unaligned += 1;
                }
                let mut previous = start;
                let mut ranges = Vec::with_capacity(words.len());
                for word in words {
                    check()?;
                    let left = number(word, "start", None)?;
                    let right = number(word, "end", None)?;
                    if !word["text"].is_string()
                        || left + EPSILON < start
                        || left + EPSILON < previous
                        || right > end + EPSILON
                    {
                        return Err(INVALID);
                    }
                    ranges.push(interval(left, right)?);
                    previous = right;
                }
                record["words"] = json!(ranges);
            }
            records.push(record);
        }
        timing.insert(kind.to_owned(), Value::Array(records));
    }
    primary.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    if primary
        .windows(2)
        .any(|pair| pair[0].1 > pair[1].0 + EPSILON)
    {
        return Err(INVALID);
    }
    check()?;
    // A duplicate key must not let the picker and the migration disagree
    // about the original media, text or timing.
    let db = rusqlite::Connection::open_in_memory().map_err(|_| UNAVAILABLE)?;
    // serde_json::Value alone would silently keep the last duplicate key.
    let duplicate: bool = db
        .query_row(
            "SELECT EXISTS(
                SELECT 1 FROM json_tree(CAST(?1 AS TEXT))
                WHERE typeof(key)='text' GROUP BY parent,key HAVING count(*)>1
            )",
            [&bytes],
            |r| r.get(0),
        )
        .map_err(|_| INVALID)?;
    if duplicate {
        return Err(INVALID);
    }
    check()?;
    drop(db);
    drop(bytes);
    // CC-31.03. Browser settings were never part of the v1 document.
    // Consent covers this copy only. A JSON path is a label for a picker,
    // never an instruction to open an arbitrary local or network file.
    let overlays = timing["overlays"].as_array().ok_or(INVALID)?;
    const ASSUMPTIONS: &str = "Use a 60 fps timeline and 48 kHz audio. Leave automatic ducking and caption burn-in off. Choose the background, dimensions and encoder later.";
    match approved_digest {
        None => {
            let mut notes = vec![ASSUMPTIONS.to_owned()];
            if !paths.is_empty() {
                notes.push(format!(
                    "Choose the original for each of {} media files after approval.",
                    paths.len()
                ));
            }
            if unaligned > 0 {
                notes.push(format!("{unaligned} captions have no word timings. Their text will be kept for review after cuts."));
            }
            if !overlays.is_empty() {
                notes.push(format!("{} legacy titles will be retained for review. Preview omits them and export is blocked.",overlays.len()));
            }
            return Ok(Migration::Review(notes));
        }
        Some(id) if id != digest => {
            return Err(Failure::Invalid(
                "The original changed. Open it again to review the new version.",
            ));
        }
        Some(_) => (),
    }
    let mut import = LegacyImport {
        name: project["name"].as_str().ok_or(INVALID)?.to_owned(),
        source_sha256: digest,
        assumptions: ASSUMPTIONS.to_owned(),
        titles: Vec::new(),
        unlinked_words: Vec::new(),
    };
    check()?;
    let mut intent = ProjectIntent::default();
    let mut media = Vec::new();
    let mut resolved = BTreeMap::new();
    for path in paths {
        check()?;
        let (asset, streams) = resolve(path)?;
        if asset.original.sha256 != asset.id.0 || asset.original.bytes == 0 {
            return Err(INVALID);
        }
        let id = asset.id.0;
        let audio = streams.iter().any(|stream| stream.kind == "audio");
        let video = streams.iter().any(|stream| stream.kind == "video");
        resolved.insert(path, (id, audio, video));
        if let std::collections::btree_map::Entry::Vacant(slot) = intent.stream_info.entry(id) {
            slot.insert(streams);
            media.push(asset);
        }
    }
    // CC-31.02. Round absolute endpoints once to the editor's 48 kHz
    // sample clock. Adjacent edits then share the same boundary.
    let sample = |ns: i64| ((i128::from(ns) * 48_000 + 500_000_000) / 1_000_000_000) as i64;
    let bounds = |range: &Value| -> Result<(i64, i64), Failure> {
        Ok((
            range[0].as_i64().ok_or(INVALID)?,
            range[1].as_i64().ok_or(INVALID)?,
        ))
    };
    let mut pieces = Vec::new();
    for kind in ["clips", "audio"] {
        for (index, record) in timing[kind].as_array().ok_or(INVALID)?.iter().enumerate() {
            check()?;
            let item = &project[kind][index];
            let &(source, sound, video) = resolved
                .get(item["sourcePath"].as_str().ok_or(INVALID)?)
                .ok_or(INVALID)?;
            let picture = kind == "clips";
            if picture && !video
                || !picture && !sound
                || picture && item["hasAudio"].as_bool() == Some(true) && !sound
            {
                return Err(Failure::Invalid(
                    "The selected original does not have the required picture or sound track.",
                ));
            }
            let lanes = if !picture {
                2
            } else if sound && item["hasAudio"] == true {
                3
            } else {
                1
            };
            let (a, b) = bounds(&record["sequence"])?;
            let (x, y) = bounds(&record["source"])?;
            let start = sample(a);
            let len = sample(b) - start;
            let offset = sample(x);
            let span = sample(y) - offset;
            if len <= 0 || span <= 0 || span > len.saturating_mul(4) || len > span.saturating_mul(4)
            {
                return Err(Failure::Invalid(
                    "A legacy edit is too short or outside the supported speed range.",
                ));
            }
            let gain =
                (100.0 * number(item, "volume", Some(if picture { 1.0 } else { 0.25 }))?).round();
            if lanes & 2 != 0 && gain > 200.0 {
                return Err(Failure::Invalid(
                    "An audio level exceeds 200%. Reduce it in a copy before importing.",
                ));
            }
            let mut track = None;
            let mut mix = None;
            if !picture {
                // Give independent v1 audio occurrences separate rows, even
                // when two instances of the same recording overlap.
                let row = u32::try_from(index)
                    .map_err(|_| INVALID)?
                    .checked_add(2)
                    .ok_or(INVALID)?;
                let role = match item["role"].as_str() {
                    Some("voice") => "Narration",
                    Some("effect") => "Effects",
                    _ => "Music",
                };
                intent.track_types.insert(row, role.into());
                intent.audio_rows = row - 1;
                track = Some(row);
                // V1 clamps fades to the played duration, including after a trim.
                let fade_in = sample(record["fadeIn"].as_i64().ok_or(INVALID)?).min(len);
                let fade_out = sample(record["fadeOut"].as_i64().ok_or(INVALID)?).min(len);
                if fade_in > 0 || fade_out > 0 {
                    mix = Some(ClipMix {
                        muted: false,
                        solo: false,
                        pan: 0,
                        envelope: Some(ClipFades {
                            offset,
                            span,
                            duration: len,
                            fade_in,
                            fade_out,
                        }),
                    });
                }
            }
            pieces.push(Splice {
                id: pieces.len() as u64 + 1,
                source,
                offset,
                start,
                len,
                lanes,
                source_len: (span != len).then_some(span),
                paired_audio: None,
                track,
                gain: (lanes & 2 != 0 && gain != 100.0).then_some(gain as u16),
                mix,
            });
        }
    }
    pieces.sort_unstable_by_key(|p| (p.start, p.id));
    let ns = Rate {
        numerator: NonZeroU32::new(1_000_000_000).unwrap(),
        denominator: NonZeroU32::MIN,
    };
    let clock = Rate {
        numerator: NonZeroU32::new(48_000).unwrap(),
        denominator: NonZeroU32::MIN,
    };
    for (index, record) in overlays.iter().enumerate() {
        check()?;
        let item = &project["overlays"][index];
        let (a, b) = bounds(&record["sequence"])?;
        import.titles.push(LegacyTitle {
            text: item["text"].as_str().ok_or(INVALID)?.to_owned(),
            scope: TimeSpan {
                start: Timestamp { ticks: a, rate: ns },
                end_exclusive: Timestamp { ticks: b, rate: ns },
            },
            x: number(item, "x", None)?,
            y: number(item, "y", None)?,
            font_size: number(item, "fontSize", Some(48.0))?,
            color: Some(item["color"].as_str().unwrap_or("#ffffff").to_owned()),
            enter: item["enter"].as_str().map(str::to_owned),
            exit: item["exit"].as_str().map(str::to_owned),
            transition_ns: record["transitionSeconds"].as_i64().ok_or(INVALID)?,
        });
    }
    // Index possible speakers by sequence start and the furthest two
    // ends in each prefix. Each word needs one binary search, even when
    // there are thousands of overlapping clips.
    let mut speakers = Vec::new();
    let mut longest: Option<&Splice> = None;
    let mut second_end = 0;
    for p in &pieces {
        check()?;
        if p.lanes & 2 == 0
            || p.track.is_some_and(|row| {
                !intent
                    .track_types
                    .get(&row)
                    .is_some_and(|name| name == "Narration")
            })
        {
            continue;
        }
        match longest {
            Some(previous) if previous.start + previous.len >= p.start + p.len => {
                second_end = second_end.max(p.start + p.len);
            }
            previous => {
                if let Some(q) = previous {
                    second_end = q.start + q.len;
                }
                longest = Some(p);
            }
        }
        speakers.push((p.start, longest.ok_or(INVALID)?, second_end));
    }
    let mut cues = Vec::new();
    for (index, record) in timing["captions"]
        .as_array()
        .ok_or(INVALID)?
        .iter()
        .enumerate()
    {
        check()?;
        let item = &project["captions"][index];
        let (a, b) = bounds(&record["sequence"])?;
        let mut words = Vec::new();
        // v1 word intervals are on the sequence clock. Link them only
        // when one source occurrence covers the complete word.
        for (i, range) in record["words"]
            .as_array()
            .ok_or(INVALID)?
            .iter()
            .enumerate()
        {
            check()?;
            let (x, y) = bounds(range)?;
            let text = item["words"][i]["text"].as_str().ok_or(INVALID)?.to_owned();
            let original_span = TimeSpan {
                start: Timestamp { ticks: x, rate: ns },
                end_exclusive: Timestamp { ticks: y, rate: ns },
            };
            let (x, y) = (sample(x), sample(y));
            let n = speakers.partition_point(|&(start, _, _)| start <= x);
            if n == 0 || x >= y {
                import
                    .unlinked_words
                    .push((index as u64, original_span, text));
                continue;
            }
            let (_, p, other_end) = speakers[n - 1];
            if p.start + p.len < y || other_end >= y {
                import
                    .unlinked_words
                    .push((index as u64, original_span, text));
                continue;
            }
            let at = |t| Timestamp {
                ticks: p.offset
                    + ((i128::from(t - p.start) * i128::from(p.source_len.unwrap_or(p.len))
                        + i128::from(p.len) / 2)
                        / i128::from(p.len)) as i64,
                rate: clock,
            };
            let (start, end_exclusive) = (at(x), at(y));
            if end_exclusive.ticks <= start.ticks {
                import
                    .unlinked_words
                    .push((index as u64, original_span, text));
                continue;
            }
            let id = WordId(intent.words.len() as u128 + 1);
            intent.words.push(SpokenWord {
                id: id.clone(),
                source: SourceId(p.source),
                text,
                timing: Some(TimeSpan {
                    start,
                    end_exclusive,
                }),
                confidence: None,
                speaker: None,
            });
            words.push(id);
        }
        let needs_alignment = words.len() != record["words"].as_array().ok_or(INVALID)?.len();
        cues.push(CaptionCue {
            text: item["text"].as_str().ok_or(INVALID)?.to_owned(),
            scope: Some(TimeSpan {
                start: Timestamp { ticks: a, rate: ns },
                end_exclusive: Timestamp { ticks: b, rate: ns },
            }),
            words,
            needs_alignment,
        });
    }
    if !cues.is_empty() {
        intent.captions.push(SubtitleTrack {
            format: "v1".into(),
            language: "und".into(),
            cues,
        });
    }
    intent.legacy_import = Some(import);
    intent.splices = Some(pieces);
    let seed = RandomState::new();
    let id = (u128::from(seed.hash_one((&digest, 0u8))) << 64)
        | u128::from(seed.hash_one((&digest, 1u8)));
    let candidate = ProjectSnapshot {
        project_id: id.to_string(),
        revision: Revision(0),
        media,
        settings: ProjectSettings {
            intent,
            timeline_rate: Rate {
                numerator: NonZeroU32::new(60).unwrap(),
                denominator: NonZeroU32::MIN,
            },
            audio_rate: clock.numerator,
            layouts: Vec::new(),
        },
        clips: Vec::new(),
        maps: Vec::new(),
        attachments: Vec::new(),
        audio: Vec::new(),
        graphics: Vec::new(),
        dependencies: Vec::new(),
        dependency_versions: Vec::new(),
    };
    // CC-31.05–06. Validate through CC-30, then reopen the private copy
    // through the normal journal path before the editor can adopt it.
    vacant()?;
    check()?;
    let update = crate::cc_032::save_transactional_snapshot(
        ctx,
        ProjectCommand::Create(&candidate),
        &destination,
    )?;
    check()?;
    let reopened =
        crate::cc_032::save_transactional_snapshot(ctx, ProjectCommand::Open, &destination)?;
    if reopened.document_digest != update.document_digest
        || reopened.project.settings != candidate.settings
    {
        return Err(INVALID);
    }
    Ok(Migration::Created(Box::new(reopened)))
}
