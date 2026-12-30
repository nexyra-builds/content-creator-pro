//! CC-182 · Organize libraries and audition alternate takes
//! Assignment: planning/tickets/CC-182.md
//! Prerequisites: CC-33, CC-35

use creator_contracts::{Failure, TaskContext, domain::*};

use serde::{Deserialize, Serialize};

/// CC-182.01. The catalog uses the content digest in SourceId, never a path as identity.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Organization {
    pub event: String,
    pub keywords: Vec<String>,
    pub rating: Option<u8>,
    pub favorite: bool,
}

/// CC-182.01–03. Predicates are ANDed, including all requested keywords.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SmartQuery {
    pub event: Option<String>,
    pub keywords: Vec<String>,
    pub min_rating: Option<u8>,
    pub favorite: Option<bool>,
    pub used: Option<bool>,
    pub missing: Option<bool>,
}

/// CC-182.04, .07. Names and member order are editable independently of identity.
#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
pub enum GroupKind {
    Chapter,
    Takes,
    Assets,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct NamedGroup {
    pub kind: GroupKind,
    pub name: String,
    /// A version label and immutable SourceId.0 for each member.
    pub versions: Vec<(String, Digest)>,
}

/// CC-182.01, .06–07. Store one batch in one local library. Reusing a group
/// key renames or regroups it. A library never moves or rewrites the media.
pub enum Change<'a> {
    Index(&'a MediaSource, &'a Organization),
    Group(u64, &'a NamedGroup),
    SaveQuery(&'a str, &'a SmartQuery),
}

#[derive(Clone, Copy)]
pub enum Collection<'a> {
    Project,
    Library,
    Smart(&'a str),
}

/// CC-182.01–07. A project revision and a library generation are separate.
/// Pass the committed project snapshot, never the result of a preview.
/// Run on the storage worker, since presence checks can involve external drives.
pub enum LibraryAction<'a> {
    Organize {
        expected: u64,
        changes: &'a [Change<'a>],
    },
    Undo {
        expected: u64,
    },
    Browse(Collection<'a>),
    Audition {
        expected: u64,
        group: u64,
        clip: ClipId,
        chosen: SourceId,
        /// Supply authorized media when adding an alternative from outside the project.
        imported: Option<&'a MediaSource>,
        store: &'a Path,
        locked: &'a [ClipId],
        audio_locked: bool,
        confirm: bool,
    },
}

pub struct LibraryItem {
    // CC-51. Display metadata is never a grant to open stored paths.
    pub label: Option<String>,
    pub summary: Option<(String, u64, u32)>,
    pub id: SourceId,
    pub path: PathBuf,
    pub organization: Organization,
    pub occurrences: usize,
    pub state: RelinkState,
}

pub struct LibraryView {
    pub items: Vec<LibraryItem>,
    pub groups: Vec<(u64, NamedGroup)>,
    pub queries: Vec<(String, SmartQuery)>,
    pub suggestions: Vec<NamedGroup>,
}

pub enum LibraryResult {
    Generation(u64),
    View(u64, LibraryView),
    /// CC-182.05. Drop a preview to cancel. Only confirmation advances the journal.
    Audition(TakeGroup, ProjectUpdate),
}

/// CC-182 · Organize libraries and audition alternate takes
///
/// Implement persistent project and reusable-library views with event organization and nondestructive takes.
///
/// A creator can find unused clips, try a replacement and return to the prior take without losing edits.
///
/// # Implementation checklist
/// - [ ] `CC-182.01` Store libraries, events, keywords, ratings, favorites and saved smart collection queries.
/// - [ ] `CC-182.02` Derive used and unused state from all active sequence occurrences.
/// - [ ] `CC-182.03` Show distinct project and library collections with missing-media states.
/// - [ ] `CC-182.04` Create named versions and A/B take groups tied to source IDs.
/// - [ ] `CC-182.05` Preview without mutation and confirm a swap as one undoable transaction.
/// - [ ] `CC-182.06` Preserve organization and alternatives after migration.
/// - [ ] `CC-182.07` Suggest groups for chapters, takes and assets and allow renaming, regrouping and undo without moving source media.
///
/// # Required behavior and failure handling
/// Audition a longer take, cancel, approve a replacement and undo it. Move source media and relink. Verify favorites, usage, prior versions and active edits survive reopening.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn group_alternate_takes(
    ctx: &TaskContext,
    library: &Path,
    project: &ProjectSnapshot,
    action: LibraryAction<'_>,
) -> Result<LibraryResult, Failure> {
    use creator_storage::{cc_032::save_transactional_snapshot, cc_035::relink_by_digest};
    use rusqlite::{Connection, OpenFlags, OptionalExtension, TransactionBehavior, params};
    use std::{
        collections::{BTreeMap, BTreeSet, HashMap},
        sync::atomic::Ordering,
    };

    const INVALID: Failure = Failure::Invalid("CC-182");
    const IO: Failure = Failure::Unavailable("CC-182");
    const APP: i32 = i32::from_be_bytes(*b"NXLB");
    const MEDIA: i32 = 1;
    const GROUP: i32 = 2;
    const QUERY: i32 = 3;
    let sql = |_: rusqlite::Error| IO;
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err(Failure::Cancelled("CC-182"))
        } else {
            Ok(())
        }
    };
    let named = |name: &str| !name.trim().is_empty() && !name.chars().any(char::is_control);
    let keywords = |words: &[String]| {
        let mut unique = BTreeSet::new();
        words
            .iter()
            .all(|w| named(w) && unique.insert(w.trim().to_lowercase()))
    };
    let valid_media = |media: &MediaSource| {
        media.id.0 == media.original.sha256
            && !media.original.path.as_os_str().is_empty()
            && media.original.bytes > 0
    };
    let valid_group = |group: &NamedGroup| {
        let mut ids = BTreeSet::new();
        let mut labels = BTreeSet::new();
        named(&group.name)
            && !group.versions.is_empty()
            && (group.kind != GroupKind::Takes || group.versions.len() > 1)
            && group.versions.iter().all(|(name, id)| {
                named(name) && ids.insert(*id) && labels.insert(name.trim().to_lowercase())
            })
    };
    check()?;
    if library.as_os_str().is_empty()
        || library == Path::new(":memory:")
        || ctx
            .project
            .is_some_and(|p| p.to_string() != project.project_id)
        || ctx.revision.is_some_and(|r| r != project.revision.0)
    {
        return Err(INVALID);
    }

    // CC-182.01, .06. Each local library has its own namespace. A v1 catalog
    // already contains its organization, queries and alternatives. Add undo
    // in place without copying, deleting or re-identifying a single object.
    let create =
        matches!(action, LibraryAction::Organize { expected: 0, changes } if !changes.is_empty());
    let mut flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NOFOLLOW;
    if create {
        flags |= OpenFlags::SQLITE_OPEN_CREATE;
    }
    // The project view also works before the first asset has been filed.
    let empty = matches!(action, LibraryAction::Browse(Collection::Project))
        && !library.try_exists().map_err(|_| IO)?;
    let mut db = if empty {
        Connection::open_in_memory()
    } else {
        Connection::open_with_flags(library, flags)
    }
    .map_err(sql)?;
    db.busy_timeout(Duration::ZERO).map_err(sql)?;
    db.pragma_update(None, "trusted_schema", false)
        .map_err(sql)?;
    let writing = matches!(
        action,
        LibraryAction::Organize { .. } | LibraryAction::Undo { .. }
    );
    let tx = db
        .transaction_with_behavior(if writing {
            TransactionBehavior::Immediate
        } else {
            TransactionBehavior::Deferred
        })
        .map_err(sql)?;
    let app: i32 = tx
        .pragma_query_value(None, "application_id", |r| r.get(0))
        .map_err(sql)?;
    let version: i32 = tx
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .map_err(sql)?;
    match (app, version) {
        (0, 0) if create || empty => {
            if tx
                .query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |r| {
                    r.get::<_, bool>(0)
                })
                .map_err(sql)?
            {
                return Err(INVALID);
            }
            tx.execute_batch(
                "CREATE TABLE catalog(kind INTEGER, key BLOB, data TEXT NOT NULL,
                PRIMARY KEY(kind,key)) WITHOUT ROWID;",
            )
            .map_err(sql)?;
            tx.pragma_update(None, "application_id", APP).map_err(sql)?;
        }
        (APP, 1 | 2) => {}
        _ => return Err(INVALID),
    }
    let legacy_audition = version == 1 && matches!(action, LibraryAction::Audition { .. });
    if version < 2 && !legacy_audition {
        tx.execute_batch(
            "CREATE TABLE generation(head INTEGER NOT NULL);
            INSERT INTO generation VALUES(0);
            CREATE TABLE history(batch INTEGER, kind INTEGER, key BLOB, previous TEXT,
                PRIMARY KEY(batch,kind,key)) WITHOUT ROWID;
            PRAGMA user_version=2;",
        )
        .map_err(sql)?;
    }
    let generation: i64 = if legacy_audition {
        0
    } else {
        tx.query_row("SELECT head FROM generation", [], |r| r.get(0))
            .map_err(sql)?
    };
    let head = u64::try_from(generation).map_err(|_| INVALID)?;
    match action {
        LibraryAction::Organize { expected, .. }
        | LibraryAction::Undo { expected }
        | LibraryAction::Audition { expected, .. }
            if expected != head =>
        {
            return Err(INVALID);
        }
        _ => {}
    }
    let mut select = tx
        .prepare("SELECT data FROM catalog WHERE kind=?1 AND key=?2")
        .map_err(sql)?;
    let mut lookup = |kind: i32, key: &[u8]| {
        select
            .query_row(params![kind, key], |r| r.get::<_, String>(0))
            .optional()
            .map_err(sql)
    };

    // CC-182.01, .04, .07. Keep only changed rows in the inverse operation.
    // Rename and regroup can update multiple lists atomically. Generation
    // always increases on undo so stale organization requests stay stale.
    if writing {
        let next = generation.checked_add(1).ok_or(INVALID)?;
        let changed = match action {
            LibraryAction::Organize { changes, .. } => {
                let mut seen = BTreeSet::new();
                let mut inverse = tx
                    .prepare("INSERT INTO history VALUES(?1,?2,?3,?4)")
                    .map_err(sql)?;
                let mut write = tx
                    .prepare(
                        "INSERT INTO catalog VALUES(?1,?2,?3)
                    ON CONFLICT(kind,key) DO UPDATE SET data=excluded.data",
                    )
                    .map_err(sql)?;
                let mut changed = false;
                for change in changes {
                    check()?;
                    let (kind, key, json) = match change {
                        Change::Index(media, labels) => {
                            if !valid_media(media)
                                || (!labels.event.is_empty() && !named(&labels.event))
                                || !keywords(&labels.keywords)
                            {
                                return Err(INVALID);
                            }
                            (
                                MEDIA,
                                media.id.0.to_vec(),
                                serde_json::to_string(&(
                                    &media.original.path,
                                    media.original.bytes,
                                    labels,
                                    &media.display_name,
                                    media.metadata.as_ref().map(|m| (&m.format, m.duration_ms, m.width)),
                                )),
                            )
                        }
                        Change::Group(id, group) if valid_group(group) => (
                            GROUP,
                            id.to_be_bytes().to_vec(),
                            serde_json::to_string(group),
                        ),
                        Change::SaveQuery(name, query)
                            if named(name) && keywords(&query.keywords) =>
                        {
                            (
                                QUERY,
                                name.as_bytes().to_vec(),
                                serde_json::to_string(query),
                            )
                        }
                        _ => return Err(INVALID),
                    };
                    if !seen.insert((kind, key.clone())) {
                        return Err(INVALID);
                    }
                    let json = json.map_err(|_| INVALID)?;
                    let previous = lookup(kind, &key)?;
                    if previous.as_ref() == Some(&json) {
                        continue;
                    }
                    inverse
                        .execute(params![next, kind, key, previous])
                        .map_err(sql)?;
                    write.execute(params![kind, key, json]).map_err(sql)?;
                    changed = true;
                }
                let mut exists = tx
                    .prepare(
                        "SELECT EXISTS(SELECT 1 FROM catalog
                    WHERE kind=?1 AND key=?2)",
                    )
                    .map_err(sql)?;
                for change in changes {
                    if let Change::Group(_, group) = change {
                        for (_, id) in &group.versions {
                            check()?;
                            if !exists
                                .query_row(params![MEDIA, id], |r| r.get::<_, bool>(0))
                                .map_err(sql)?
                            {
                                return Err(INVALID);
                            }
                        }
                    }
                }
                changed
            }
            LibraryAction::Undo { .. } => {
                let batch: Option<i64> = tx
                    .query_row("SELECT max(batch) FROM history", [], |r| r.get(0))
                    .map_err(sql)?;
                let batch = batch.ok_or(INVALID)?;
                tx.execute(
                    "DELETE FROM catalog WHERE (kind,key) IN
                    (SELECT kind,key FROM history WHERE batch=?1)",
                    [batch],
                )
                .map_err(sql)?;
                tx.execute(
                    "INSERT INTO catalog SELECT kind,key,previous FROM history
                    WHERE batch=?1 AND previous IS NOT NULL",
                    [batch],
                )
                .map_err(sql)?;
                tx.execute("DELETE FROM history WHERE batch=?1", [batch])
                    .map_err(sql)?;
                true
            }
            _ => return Err(INVALID),
        };
        if changed
            && tx
                .execute(
                    "UPDATE generation SET head=?1 WHERE head=?2",
                    params![next, generation],
                )
                .map_err(sql)?
                != 1
        {
            return Err(INVALID);
        }
        check()?;
        drop(select);
        tx.commit().map_err(sql)?;
        return Ok(LibraryResult::Generation(if changed {
            next as u64
        } else {
            head
        }));
    }

    // CC-182.04–05. Resolve an A/B member by content. Keep the instance,
    // trim, map, audio and attached edits. A longer source supplies handles
    // without shifting the next clip. Never authorize reads from a saved path.
    if let LibraryAction::Audition {
        group,
        clip,
        chosen,
        imported,
        store,
        locked,
        audio_locked,
        confirm,
        ..
    } = action
    {
        let row = lookup(GROUP, &group.to_be_bytes())?.ok_or(INVALID)?;
        let group: NamedGroup = serde_json::from_str(&row).map_err(|_| INVALID)?;
        let current = project.clips.iter().find(|c| c.id == clip).ok_or(INVALID)?;
        let member = |id: SourceId| group.versions.iter().any(|v| v.1 == id.0);
        if ctx.project.is_none()
            || group.kind != GroupKind::Takes
            || !valid_group(&group)
            || !member(current.source)
            || !member(chosen)
            || current.source == chosen
        {
            return Err(INVALID);
        }
        drop(select);
        drop(tx);
        drop(db);
        // A preview intentionally retains the base revision. It must never
        // authorize a different occurrence, trim or imported file on release.
        // Ask CC-32 for the immutable head without checkpoint/backup writes.
        let mut edit = EditPlan {
            expected: project.revision,
            media: vec![],
            removed: vec![],
            upsert: vec![],
            maps: vec![],
            links: vec![],
            overlays: vec![],
            audio: vec![],
            warnings: vec![],
        };
        let scope = Selection::Clips(vec![clip]);
        let read = EditRequest {
            expected: project.revision,
            action: EditAction::Preview(&edit),
            scope: &scope,
            locked,
            audio_locked,
            retention: HistoryRetention::KeepAll,
        };
        let mut base =
            save_transactional_snapshot(ctx, ProjectCommand::Edit(&read), store)?.project;
        if base.clips.iter().find(|c| c.id == clip) != Some(current) {
            return Err(INVALID);
        }
        let source = match (base.media.iter().find(|m| m.id == chosen), imported) {
            (Some(m), None) | (None, Some(m)) if m.id == chosen && valid_media(m) => m,
            _ => return Err(INVALID),
        };
        let old = base
            .media
            .iter()
            .find(|m| m.id == current.source)
            .ok_or(INVALID)?;
        let previous = old
            .streams
            .iter()
            .find(|s| s.index == current.stream)
            .ok_or(INVALID)?;
        let next = source
            .streams
            .iter()
            .find(|s| s.index == current.stream)
            .ok_or(INVALID)?;
        let end = current.original.end_exclusive;
        let duration = source.metadata.as_ref().ok_or(INVALID)?.duration_ms;
        if previous.time_base != next.time_base
            || previous.geometry.is_some() != next.geometry.is_some()
            || (previous.geometry.is_none() && previous.codec != next.codec)
            || current.original.start.ticks < 0
            || end.ticks <= current.original.start.ticks
            || i128::from(end.ticks) * i128::from(end.rate.denominator.get()) * 1000
                > i128::from(duration) * i128::from(end.rate.numerator.get())
        {
            return Err(INVALID);
        }
        if relink_by_digest(ctx, source, RelinkAction::Inspect)?.state != RelinkState::Ready {
            return Err(IO);
        }
        // A lane bound to this clip is the same occurrence. Preserve its
        // scope, envelope and role. Independent narration never switches.
        if let Some(index) = base
            .attachments
            .iter()
            .find(|a| a.child == clip)
            .and_then(|a| a.policy.mix_lane)
        {
            if audio_locked {
                return Err(INVALID);
            }
            edit.audio = std::mem::take(&mut base.audio);
            edit.audio.get_mut(index as usize).ok_or(INVALID)?.source = chosen;
        }
        drop(base);
        // CC-33 requires a time scope for explicit mix edits. The linked
        // lane shares this exact interval. Preserve the clip-only scope
        // for picture swaps, which cannot edit an independent mix.
        let scope = if edit.audio.is_empty() {
            scope
        } else {
            Selection::Range(current.sequence)
        };
        edit.media.extend(imported.cloned());
        edit.upsert.push(Occurrence {
            source: chosen,
            ..current.clone()
        });
        let request = EditRequest {
            expected: project.revision,
            action: if confirm {
                EditAction::Apply(&edit)
            } else {
                EditAction::Preview(&edit)
            },
            scope: &scope,
            locked,
            audio_locked,
            retention: HistoryRetention::KeepAll,
        };
        let update = save_transactional_snapshot(ctx, ProjectCommand::Edit(&request), store)?;
        let takes = TakeGroup {
            alternatives: group.versions.iter().map(|v| SourceId(v.1)).collect(),
            chosen,
            tags: group.versions.into_iter().map(|v| v.0).collect(),
        };
        return Ok(LibraryResult::Audition(takes, update));
    }

    // CC-182.01–03. A project also contains unfiled imports. The reusable
    // library also contains originals unused by this project. Prefer current
    // locations after a CC-35 relink, leaving keywords keyed to the digest.
    let LibraryAction::Browse(collection) = action else {
        return Err(INVALID);
    };
    let project_only = matches!(collection, Collection::Project);
    let mut current = HashMap::with_capacity(project.media.len());
    for source in &project.media {
        check()?;
        if !valid_media(source) || current.insert(source.id.0, (source, 0usize)).is_some() {
            return Err(INVALID);
        }
    }
    let mut sources = BTreeMap::new();
    let mut groups = vec![];
    let mut queries = vec![];
    let decode = |json: &str| -> Result<(PathBuf, u64, Organization, Option<String>, Option<(String, u64, u32)>), Failure> {
        serde_json::from_str(json).or_else(|_| {
            // CC-51. Older local catalogs had no title or duration.
            serde_json::from_str(json).map(|(path, bytes, labels)| (path, bytes, labels, None, None))
        }).map_err(|_| INVALID)
    };
    {
        let mut statement = tx
            .prepare(
                "SELECT kind,key,data FROM catalog WHERE kind >= ?1
            ORDER BY kind,key",
            )
            .map_err(sql)?;
        let mut rows = statement
            .query([if project_only { GROUP } else { MEDIA }])
            .map_err(sql)?;
        while let Some(row) = rows.next().map_err(sql)? {
            check()?;
            let key: Vec<u8> = row.get(1).map_err(sql)?;
            let data: String = row.get(2).map_err(sql)?;
            match row.get(0).map_err(sql)? {
                MEDIA => {
                    let id: Digest = key.try_into().map_err(|_| INVALID)?;
                    sources.insert(id, decode(&data)?);
                }
                GROUP => {
                    let id = u64::from_be_bytes(key.try_into().map_err(|_| INVALID)?);
                    let group: NamedGroup = serde_json::from_str(&data).map_err(|_| INVALID)?;
                    if !valid_group(&group) {
                        return Err(INVALID);
                    }
                    if !project_only || group.versions.iter().any(|v| current.contains_key(&v.1)) {
                        groups.push((id, group));
                    }
                }
                QUERY => {
                    let name = String::from_utf8(key).map_err(|_| INVALID)?;
                    let filter: SmartQuery = serde_json::from_str(&data).map_err(|_| INVALID)?;
                    queries.push((name, filter));
                }
                _ => return Err(INVALID),
            }
        }
    }
    if project_only {
        for (&id, (m, _)) in &current {
            check()?;
            let labels = lookup(MEDIA, &id)?
                .as_deref()
                .map(decode)
                .transpose()?
                .map(|v| v.2)
                .unwrap_or_default();
            sources.insert(id, (m.original.path.clone(), m.original.bytes, labels, None, None));
        }
    }
    check()?;
    drop(select);
    tx.commit().map_err(sql)?;
    drop(db);

    // Count each occurrence, including independent audio lanes, overlays and
    // alternate layout layers. Never infer usage from import or A/B membership.
    let mut linked = HashMap::new();
    let mut counted = vec![false; project.audio.len()];
    for edge in &project.attachments {
        if let Some(lane) = edge.policy.mix_lane {
            if lane as usize >= counted.len()
                || linked.insert(edge.child.0, lane as usize).is_some()
            {
                return Err(INVALID);
            }
        }
    }
    let mut count = |id: SourceId| {
        check()?;
        current.get_mut(&id.0).ok_or(INVALID)?.1 += 1;
        Ok::<_, Failure>(())
    };
    for clip in &project.clips {
        count(clip.source)?;
        if let Some(index) = linked.get(&clip.id.0) {
            let lane = &project.audio[*index];
            if lane.source != clip.source || lane.stream != clip.stream || counted[*index] {
                return Err(INVALID);
            }
            counted[*index] = true;
        }
    }
    for (track, already_counted) in project.audio.iter().zip(counted) {
        if !already_counted {
            count(track.source)?;
        }
    }
    for id in
        project
            .graphics
            .iter()
            .chain(
                project
                    .settings
                    .layouts
                    .iter()
                    .flat_map(|layout| &layout.layers),
            )
            .filter_map(|g| g.source)
            .chain(project.settings.layouts.iter().filter_map(
                |layout| match layout.style.background {
                    Background::Image(id) => Some(id),
                    _ => None,
                },
            ))
    {
        count(id)?;
    }
    let all = SmartQuery::default();
    let query = match collection {
        Collection::Smart(key) => {
            &queries
                .iter()
                .find(|(name, _)| name == key)
                .ok_or(INVALID)?
                .1
        }
        _ => &all,
    };
    let required: Vec<_> = query
        .keywords
        .iter()
        .map(|w| w.trim().to_lowercase())
        .collect();
    let mut items = vec![];
    for (key, (path, bytes, organization, label, summary)) in sources {
        check()?;
        let active = current.get(&key);
        let occurrences = active.map_or(0, |entry| entry.1);
        if query.used.is_some_and(|v| v != (occurrences > 0))
            || query.favorite.is_some_and(|v| v != organization.favorite)
            || query
                .event
                .as_ref()
                .is_some_and(|v| v != &organization.event)
            || query
                .min_rating
                .is_some_and(|v| organization.rating.is_none_or(|n| n < v))
            || !required.iter().all(|w| {
                organization
                    .keywords
                    .iter()
                    .any(|k| k.trim().to_lowercase() == *w)
            })
        {
            continue;
        }
        // CC-35 Inspect uses presence and size only. No stored path grants
        // content access or triggers a decoder or a hash of the media.
        let id = SourceId(key);
        let stored = MediaSource {
            id,
            display_name: None,
            original: FileRecord {
                path,
                bytes,
                sha256: key,
            },
            streams: vec![],
            metadata: None,
            sampled_sha256: None,
        };
        let media = active.map_or(&stored, |entry| entry.0);
        let state = relink_by_digest(ctx, media, RelinkAction::Inspect)?.state;
        if query
            .missing
            .is_some_and(|v| v != (state != RelinkState::Ready))
        {
            continue;
        }
        items.push(LibraryItem {
            label: media.display_name.clone().or(label),
            summary: media.metadata.as_ref().map(|m| (m.format.clone(), m.duration_ms, m.width)).or(summary),
            id,
            path: media.original.path.clone(),
            organization,
            occurrences,
            state,
        });
    }

    // CC-182.07. Group event chapters, numbered takes within the same event
    // and reusable assets. These proposals have no persistent side effect.
    let mut chapters = BTreeMap::<String, Vec<_>>::new();
    let mut takes = BTreeMap::<(String, String), Vec<_>>::new();
    let mut assets = Vec::new();
    for item in &items {
        check()?;
        let event = &item.organization.event;
        let title = item.path.file_stem().unwrap_or_default().to_string_lossy();
        let stem =
            title.trim_end_matches(|ch: char| ch.is_ascii_digit() || matches!(ch, ' ' | '-' | '_'));
        // Duplicate display names are common after importing camera cards.
        let append = |members: &mut Vec<(String, Digest)>| {
            members.push((format!("{} · {}", title, members.len() + 1), item.id.0));
        };
        if !event.is_empty() {
            append(chapters.entry(event.clone()).or_default());
        }
        if !stem.is_empty() {
            append(
                takes
                    .entry((event.clone(), stem.to_lowercase()))
                    .or_default(),
            );
        }
        if item.occurrences != 1 {
            append(&mut assets);
        }
    }
    let mut suggestions: Vec<_> = chapters
        .into_iter()
        .map(|(name, versions)| NamedGroup {
            name,
            kind: GroupKind::Chapter,
            versions,
        })
        .collect();
    for ((_, name), versions) in takes {
        if versions.len() > 1 {
            suggestions.push(NamedGroup {
                name,
                kind: GroupKind::Takes,
                versions,
            });
        }
    }
    if !assets.is_empty() {
        suggestions.push(NamedGroup {
            name: "Reusable assets".into(),
            kind: GroupKind::Assets,
            versions: assets,
        });
    }
    check()?;
    Ok(LibraryResult::View(
        head,
        LibraryView {
            items,
            groups,
            queries,
            suggestions,
        },
    ))
}
