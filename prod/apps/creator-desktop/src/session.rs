//! CC-08, CC-30, CC-32, CC-33, CC-36, CC-50, CC-84. Project packets and live stores.
//! Legacy stored paths never authorize reads; packet assets are validated before use.
use serde::{Deserialize, Serialize};
use creator_resources::file_access::{Grants, Kind, sandboxed};
use std::{path::PathBuf, sync::Arc};
mod history;
pub use history::Version;
pub type CaptionLines = Arc<Vec<(i64, i64, String)>>;
pub use creator_contracts::domain::CAPTION_BAND as BAND;

/// CC-45. The UI hands off a constant-time immutable snapshot on Save.
/// Serialization and storage stay on the blocking executor.
type Assets = Arc<Vec<Asset>>;

// Only verified, transient probe data. The key conveys no path or read grant.
pub(super) static INSPECTED: std::sync::Mutex<std::collections::VecDeque<(([u8;32], u64), creator_probe::MediaInfo)>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Asset {
    pub path: PathBuf,
    /// CC-30 / CC-36 / CC-84. Display text never supplies an I/O path or grant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
    pub format: String,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub streams: Vec<creator_probe::StreamInfo>,
    #[serde(skip)]
    pub inspected: bool,
    /// CC-33. Identity of the explicitly inspected bytes, never read from a list.
    #[serde(skip)]
    pub identity: Option<([u8; 32], u64)>,
    /// CC-35. Preserve the source ID independently of its current path.
    #[serde(skip)]
    pub source_id: Option<[u8; 32]>,
    #[serde(skip)]
    pub sampled_sha256: Option<[u8; 32]>,
    /// CC-35. A stat result is status information, never a read grant.
    #[serde(skip)]
    pub unavailable: Option<&'static str>,
}
impl Asset {
    pub fn name(&self) -> String {
        self.display_name.as_deref().map(std::borrow::Cow::Borrowed)
            .unwrap_or_else(|| self.path.file_name().unwrap_or_default().to_string_lossy())
            .chars()
            .filter(|v| !v.is_control())
            .collect()
    }
}
#[derive(Debug, Clone, Default)]
pub struct Session {
    pub grants: Grants,
    pub band: CaptionLines,
    pub band_locale: String,
    pub edit_band: bool,
    pub speech_pcm: bool,
    pub shots:Arc<Vec<([u8;32],u64,bool)>>,
    pub buses:Arc<std::collections::BTreeMap<u32,(String,bool)>>,
    pub scene_options:(bool,Option<[u8;32]>),
    pub reviews:Arc<Vec<creator_contracts::domain::AutomationDecision>>,
    pub chapters:Arc<Vec<creator_contracts::domain::Chapter>>,
    pub connections:Arc<std::collections::BTreeMap<u64,u64>>,
    pub placement_choice:Option<(&'static str,bool)>,
    /// One-shot intent for a double-click lift across matching rows.
    pub lifted_to_layer: Option<u64>,
    pub inventory_only: bool,
    pub new_card:Option<(Option<u64>,creator_contracts::domain::GraphicCard)>,
    pub animation: Option<Arc<creator_contracts::domain::SceneSources>>,
    pub layouts_v1:Arc<creator_contracts::domain::LayoutBook>,
    pub frame_recipe:Option<creator_contracts::domain::FrameRecipe>,
    pub poses: Arc<std::collections::BTreeMap<u64,creator_contracts::domain::CanvasPose>>,
    pub focus: Arc<std::collections::BTreeMap<u64,(i64,i64,[u16;4],u16,bool)>>,
    pub scene_placements: Arc<std::collections::BTreeMap<u64,(String,i16,i16,u16,Option<u32>)>>,
    pub scene_media: Arc<std::collections::BTreeMap<String,creator_contracts::domain::SceneBinding>>,
    // CC-81. Derived from the opened project; never serialize UI selection.
    pub frame_ticks: i64,
    pub transcript: Arc<Vec<([u8;32], String, i64, i64)>>,
    /// CC-31.04. Rebuilt from the committed cues on edit, undo and reopen.
    pub caption_review_ms: Option<u64>,
    /// CC-32. The writable local store; never point writers at a packet.
    pub file: Option<PathBuf>,
    /// CC-36 / CC-50. Public document name, independent of its local working store.
    pub document: Option<PathBuf>,
    /// CC-36. Bind replacement to the exact packet last opened or published.
    pub packet_identity: Option<([u8; 32], u64)>,
    /// CC-32 / CC-36. Every worker retains the files and their recovery lease.
    pub workspace: Option<Arc<Workspace>>,
    /// CC-32 / CC-36 / CC-50. Independently recoverable historical packets.
    pub versions: Arc<Vec<Version>>,
    pub versions_loaded: Option<std::time::Instant>,
    /// Derived from the same committed snapshot as the media cards. Export
    /// still checks the live revision and source grants before encoding.
    pub sequence_seconds: Option<f64>,
    pub audio_rows: u32,
    // CC-47. Build immutable row indexes on the session worker, never per playhead tick.
    // CC-82/95. Derived once on the session worker, shared by all views of
    // this revision. Intervals contain start, running maximum end and slot.
    pub overlay_intervals: Arc<Vec<(i64, i64, usize)>>,
    pub occurrence_index: Arc<std::collections::BTreeMap<u64, usize>>,
    pub row_index: Arc<std::collections::BTreeMap<u64, Vec<usize>>>,
    pub source_index: Arc<std::collections::BTreeMap<[u8;32], usize>>,
    pub locked_clips: Arc<std::collections::BTreeSet<u128>>,
    pub audio_locked: bool,
    pub track_types: Arc<std::collections::BTreeMap<u32, String>>,
    /// Ordered (stable ID, display name, role) cached once per committed head.
    pub rows: Arc<Vec<(u64, String, &'static str)>>,
    pub implicit: bool,
    pub layer_labels: Arc<std::collections::BTreeMap<u64,String>>,
    pub acoustic: Vec<creator_contracts::domain::AcousticEdit>,
    pub monitor_stems: bool,
    pub export_stems: bool,
    pub wait_scan: bool,
    /// Private paused preview only. Retain Parallax when aiming in picture coordinates.
    pub camera_targeting: bool,
    pub transitions: Vec<creator_contracts::domain::Transition>,
    pub splices: Option<Arc<Vec<creator_contracts::domain::Splice>>>,
    pub trade_show: Arc<std::collections::BTreeMap<[u8; 32], u32>>,
    pub active_version: Option<u64>,
    /// CC-32 / CC-36. Validated authored-document digest -> portable digest.
    /// This cache owns no paths or read grants and never keys by revision alone.
    pub history_fingerprint: Option<([u8; 32], [u8; 32])>,
    /// CC-32 / CC-36. Keep an explicitly opened retained version immutable.
    pub history_access: Option<Arc<std::fs::File>>,
    /// CC-32 / CC-33. Only the current project and revision can accept edits.
    pub project: Option<(u128, u64)>,
    pub maintenance_pending: bool,
    /// CC-34. A one-time reopening status, never a grant to read media.
    pub job_notice: Option<&'static str>,
    /// CC-50. Open never inherits permission from a different project.
    pub approved: Arc<std::collections::BTreeMap<PathBuf, ([u8; 32], u64)>>,
    pub items: Assets,
    pub selected: Option<usize>,
    pub dirty: bool,
}

/// CC-32.02–06 / CC-36.05. A private working directory is recoverable only
/// after its owning process exits. The final live worker performs cleanup.
#[derive(Debug)]
pub struct Workspace {
    directory: PathBuf,
    _lease: std::fs::File,
    cleanup: std::sync::atomic::AtomicBool,
}
impl Workspace {
    pub fn path(&self) -> &std::path::Path {
        &self.directory
    }
    /// CC-32 / CC-50. Only the accepted UI result may own recovery cleanup.
    pub fn accept(&self) {
        self.cleanup.store(true, std::sync::atomic::Ordering::Release);
    }
}
impl Drop for Workspace {
    fn drop(&mut self) {
        // Retain the lease through deletion so another app cannot recover a
        // directory while its last asynchronous worker is releasing it.
        if self.cleanup.load(std::sync::atomic::Ordering::Acquire) {
            let _ = std::fs::remove_dir_all(&self.directory);
        }
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Recovery {
    schema: u8,
    document: PathBuf,
    sha256: [u8; 32],
    bytes: u64,
    project: String,
    #[serde(default)]
    restored_revision: Option<u64>,
    #[serde(default)]
    active_version: Option<u64>,
}
#[derive(Serialize, Deserialize)]
struct List {
    schema: String,
    items: Assets,
}
const FORMAT: &str = "nexyra/ccp-media-list/1";

/// CC-35. Detached, revision-bound candidate rows shown before any reassignment.
#[derive(Clone, Debug)]
pub struct RelinkFile {
    pub path: PathBuf,
    pub sha256: [u8; 32],
    pub bytes: u64,
    pub sampled_sha256: [u8; 32],
    pub metadata: Option<(String, u64, u32, u32)>,
    pub verified: bool,
}
#[derive(Clone, Debug)]
pub struct RelinkSource {
    pub id: [u8; 32],
    pub original: PathBuf,
    pub state: &'static str,
    pub candidates: Vec<RelinkFile>,
    pub selected: Option<usize>,
    pub notices: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct RelinkPreview {
    pub grants: Grants,
    pub project: (u128, u64),
    pub sources: Vec<RelinkSource>,
}
/// CC-36. Retain only the explicit portable-open inputs while dependencies
/// are resolved. The current editor session remains separate and untouched.
#[derive(Clone, Debug)]
pub struct PortableReview {
    pub grants: Grants,
    pub bundle: (PathBuf, [u8; 32], u64),
    /// CC-31. A v1 copy is staged in a new private workspace after approval.
    pub destination: Option<PathBuf>,
    pub originals: Vec<(PathBuf, [u8; 32], u64)>,
    pub issues: Vec<String>,
}
#[derive(Clone, Debug)]
pub enum Change {
    Imported(Asset, Grants),
    Reopened(Session),
    Saved(Session),
    History(Session),
    Restored(Session),
    Edited(Session, &'static str),
    RelinkPreview(Arc<RelinkPreview>),
    Stems(PathBuf, bool),
    PortableCreated(PathBuf, bool),
    PortableNeeds(Arc<PortableReview>),
    DependencyIssues(Arc<Vec<String>>),
    Cancelled,
}
pub type Reply = Result<Change, String>;

/// CC-08, CC-84. Local permission comes from the picker or an explicit drop.
/// Probe in a separate process, then commit in one update only on success.
pub fn inspect(path: PathBuf) -> Reply {
    let info = creator_probe::inspect(&path)?;
    Ok(Change::Imported(Asset {
        display_name: path.file_name().map(|name| name.to_string_lossy()
            .chars().filter(|ch| !ch.is_control()).collect::<String>())
            .filter(|name| !name.is_empty()),
        path,
        format: info.format,
        duration_ms: info.duration_ms,
        width: info.width,
        height: info.height,
        streams: info.streams,
        inspected: true,
        identity: None,
        source_id: None,
        sampled_sha256: None,
        unavailable: None,
    }, Grants::default()))
}
/// CC-50. Decode the entire staged document before replacing the current list.
fn read_list(path: PathBuf) -> Reply {
    // CC-50.03–05. Bind Save only to an actual project file. Do not open
    // through a symlink that a later atomic replacement would overwrite.
    if !path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ccplist"))
        || !path.symlink_metadata().is_ok_and(|m| m.is_file())
    {
        return Err("Choose a regular .ccplist project file.".into());
    }
    let file =
        std::fs::File::open(&path).map_err(|_| "Cannot open this list. Check file permissions.")?;
    let draft: List = serde_json::from_reader(std::io::BufReader::new(file))
        .map_err(|_| "This file is not a readable Content Creator Pro media list.")?;
    if draft.schema != FORMAT
        || draft.items.iter().any(|a| {
            a.path.as_os_str().is_empty()
                || a.display_name.as_ref().is_some_and(|name| name.is_empty()
                    || name.len() > 4096 || name.chars().any(char::is_control))
                || (a.duration_ms == 0
                    && !(creator_probe::is_still(&a.format) && a.width > 0 && a.height > 0))
                || (a.width == 0) != (a.height == 0)
        })
    {
        return Err("Unsupported or incomplete media list. Your current list is unchanged.".into());
    }
    Ok(Change::Reopened(Session {
        file: Some(path),
        items: draft.items,
        ..Session::default()
    }))
}
/// CC-119. Freeze the range when the inspector applies the edit. Keep
/// verified input files alive independently of subsequent viewer changes.
pub struct CombineSelection {
    pub start: i64,
    pub end: i64,
    pub layers: std::collections::BTreeSet<u64>,
    pub inputs: Arc<std::sync::Mutex<Option<crate::export::TimelineInputs>>>,
}

pub enum Job {
    Stems(Session),
    SceneClip(Session, Arc<crate::SceneMovie>, bool, i64, Option<u64>, ([i16;2],u16,Option<u32>),
        Arc<std::sync::Mutex<creator_contracts::domain::SceneProgress>>),
    SceneRevision(Session, Arc<creator_contracts::domain::SceneSources>),
    Import(Option<Vec<PathBuf>>, Session),
    DeleteMedia(Session, usize),
    /// CC-36 / CC-78. Import only the finalized HD composite, even in an unnamed draft.
    Take(PathBuf, Session),
    /// CC-50 / CC-84. Typed pickers reuse the existing verified import transaction.
    Upload(&'static str, Session),
    New,
    Sample,
    Open,
    /// CC-36 / CC-50. An OS document-open event supplies the explicit file grant.
    OpenPath(PathBuf),
    /// CC-36 / CC-50. Internal restore reads the exact historical packet.
    OpenSnapshot(PathBuf),
    Save(Session),
    /// CC-32 / CC-50. Background protection never opens a naming dialog.
    AutoSave(Session),
    /// CC-32 / CC-36. Independent five-minute historical snapshot.
    Snapshot(Session, String),
    History(Session),
    Restore(Session, Version),
    /// CC-32 / CC-36 / CC-50. Publish a named packet without dropping live history.
    SaveAs(Session),
    // Target lane, audio row, 48 kHz insertion point, optional range end and completed mic take.
    Layer(Session, u8, u32, i64, Option<i64>, Option<PathBuf>),
    // CC-102/213. Defer copying the timeline and reflowing layout geometry
    // until the revision-bound project worker owns the edit.
    Layout {
        session: Session,
        raw: Option<creator_contracts::domain::Splice>,
        size: Option<[u32; 2]>,
        select: Option<usize>,
        reflow: bool,
        caption: Option<[u8; 2]>,
        destination: Option<(bool, creator_contracts::domain::DeliveryDraft)>,
    },
    Retime(Session, Option<creator_contracts::domain::Splice>, u32, creator_contracts::domain::Rate, Option<(i64,i64,bool)>),
    Splices(Session, Vec<creator_contracts::domain::Splice>, Option<CombineSelection>, Vec<(u64,u64)>),
    Undo(Session),
    Redo(Session),
    /// CC-35. Preview first; only an explicit Apply writes the project.
    Locate(Session, usize),
    RelinkFolder(Session),
    ApplyRelink(Session, Arc<RelinkPreview>),
    /// CC-36. An empty selection is a project snapshot with external originals.
    Consolidate(Session, Vec<[u8; 32]>),
    ResolvePortable(Arc<PortableReview>),
}
/// CC-84. Published by the existing import worker, never by a second file scan.
#[derive(Default, Clone)]
pub struct ImportProgress {
    pub name: String,
    pub ordinal: usize,
    pub count: usize,
    pub bytes: u64,
    pub size: u64,
    pub started: Option<std::time::Instant>,
}

/// CC-31 / CC-32 / CC-33 / CC-34 / CC-35 / CC-36 / CC-50 / CC-51 / CC-54 / CC-84.
/// The native dialog runs asynchronously with the application's native parent.
/// Hashing, snapshot recovery and commits stay off the window thread.
pub async fn handle(
    job: Job,
    context: Arc<creator_contracts::TaskContext>,
    dialog: rfd::AsyncFileDialog,
    progress: Option<Arc<std::sync::Mutex<ImportProgress>>>,
) -> Reply {
    use creator_contracts::{Failure, TaskContext, domain::*};
    use creator_storage::cc_032::save_transactional_snapshot;
    use sha2::{Digest as _, Sha256};
    use std::{
        hash::{BuildHasher, RandomState},
        io::{Read,Seek},
        sync::atomic::Ordering,
    };

    let originals = |items: &[Asset]| -> Option<Vec<Splice>> {
        let mut ends = [0i64; 3];
        let mut cuts = Vec::with_capacity(items.len());
        for a in items {
            let still = creator_probe::is_still(&a.format);
            let sound = a.streams.iter().any(|s| s.kind == "audio");
            let (index, lanes) = if still {
                (2, 4)
            } else if a.width > 0 {
                (0, if sound { 3 } else { 1 })
            } else if sound {
                (1, 2)
            } else {
                return None;
            };
            let len = if still {
                240000
            } else {
                i64::try_from(a.duration_ms).ok()?.checked_mul(48)?
            };
            if len <= 0 {
                return None;
            }
            cuts.push(Splice {
                id: cuts.len() as u64 + 1,
                source: a.source_id.or_else(|| a.identity.map(|s| s.0))?,
                start: ends[index],
                offset: 0,
                len,
                lanes,
                source_len: None,
                paired_audio: None,
                track: (lanes == 2).then_some(1),
                gain: None, mix: None,
            });
            ends[index] = ends[index].checked_add(len)?;
        }
        cuts.sort_by_key(|p| (p.start, p.id));
        Some(cuts)
    };
    // Native graph projects share the exact same occurrence projection on
    // open and when verifying the saved stem selection (CC-07 / CC-82).
    let project_roots = |project: &ProjectSnapshot| {
        // IDs index the current revision only. Native IDs can be 128-bit.
        let children=project.attachments.iter().filter(|a|a.parent.is_some()).map(|a|a.child.0)
            .collect::<std::collections::BTreeSet<_>>();
        let ticks=|v:Timestamp|->Option<i64>{
            let d=i128::from(v.rate.numerator.get());
            let n=(i128::from(v.ticks)*48000*i128::from(v.rate.denominator.get())+d/2)/d;
            (0..=i128::from(i64::MAX/4)).contains(&n).then_some(n as i64)
        };
        let roots=project.clips.iter().enumerate().filter(|(_,c)|!children.contains(&c.id.0)).map(|(i,c)|{
            let a=project.media.iter().find(|m|m.id==c.source)?;
            let video=a.streams.iter().any(|s|s.index==c.stream && s.geometry.is_some());
            let offset=ticks(c.original.start)?;
            let start=ticks(c.sequence.start)?;
            let len=ticks(c.sequence.end_exclusive)?-start;
            let span=ticks(c.original.end_exclusive)?-offset;
            (span>0 && len>0).then_some(Splice{id:i as u64+1,source:c.source.0,start,offset,len,
                lanes:if video{1}else{2},track:None,gain:None,mix:None,source_len:(span!=len).then_some(span),paired_audio:None})
        }).collect::<Option<Vec<_>>>();
        roots.filter(|v| !v.is_empty())
    };
    // CC-41. One frozen graph writes all aligned buses into a new directory.
    // Only retain it once every channel and its routing manifest are complete.
    if let Job::Stems(mut mix)=job {
        let Some(folder)=dialog.set_title(crate::ui::translate("Save audio stems in a new subfolder").as_ref()).pick_folder().await else {
            return Ok(Change::Cancelled);
        };
        return tokio::task::spawn_blocking(move || -> Reply {
            let ctx=context.as_ref();
            #[cfg(target_os = "macos")]
            let _folder_access = creator_resources::file_access::picked(folder.path(), true);
            let pieces=mix.splices.as_deref().ok_or("No audio timeline.")?;
            let end=pieces.iter().map(|p|p.start+p.len).max().ok_or("Empty timeline.")?;
            let tracks=pieces.iter().filter(|p|p.lanes&2!=0).map(|p|p.track.unwrap_or_default())
                .collect::<std::collections::BTreeSet<_>>();
            if tracks.is_empty() || end<=0 {return Err("Add audio before exporting stems.".into());}
            if ctx.cancelled.load(Ordering::Acquire){return Ok(Change::Cancelled);}
            // CC-07. Freeze attribution from the same revision as the audio,
            // before opening any output. An unsaved mix has no asset register.
            let credits = if let Some(store) = &mix.file {
                let mut snapshot = save_transactional_snapshot(ctx, ProjectCommand::Open, store)
                    .map_err(|_| "Cannot read the saved project for stem export.")?.project;
                if mix.implicit && snapshot.settings.intent.splices.is_none()
                    && snapshot.clips.is_empty() && snapshot.audio.is_empty()
                    && snapshot.graphics.is_empty() && snapshot.maps.is_empty()
                    && snapshot.attachments.is_empty() && snapshot.settings.layouts.is_empty()
                {
                    snapshot.settings.intent.splices = originals(&mix.items);
                } else if snapshot.settings.intent.splices.is_none() && !snapshot.clips.is_empty() {
                    snapshot.settings.intent.splices = project_roots(&snapshot);
                }
                if snapshot.settings.intent.splices.as_ref() != Some(pieces)
                    || snapshot.settings.intent.buses != *mix.buses
                    || snapshot.settings.intent.trade_show != *mix.trade_show
                {
                    return Err("Save the current audio timeline before exporting stems.".into());
                }
                creator_platform::cc_007::isolate_delivery_layers(ctx, &snapshot, None)
                    .map_err(|_| "Check the project revision and asset credits before exporting stems.")?.1
            } else {
                Vec::new()
            };
            let directory=tempfile::Builder::new().prefix("Content Creator Pro - Stems - ").tempdir_in(folder.path())
                .map_err(|_|"Choose a writable folder for audio stems.")?;
            let mut inputs:crate::export::TimelineInputs=(tempfile::tempdir().map_err(|_|"Cannot stage audio sources.")?,Default::default());
            let settings=creator_resources::Settings::load().unwrap_or_default();
            let budget=creator_resources::Hardware::detect().budget(&settings);
            mix.export_stems=true;
            let (cmd,_)=crate::export::render_splices(ctx,&mix,Some(directory.path()),budget.threads,None,
                Some((false,0,end,48000,360,None)),&mut inputs)?;
            creator_delivery::cc_214::capture(ctx,cmd,1024,std::time::Duration::from_secs(86400), Some((&|_| {}, None)))?;
            let rows = mix.rows.iter().map(|(id, name, kind)| (*id, (name, *kind)))
                .collect::<std::collections::BTreeMap<_, _>>();
            let mut lanes=Vec::with_capacity(tracks.len());
            for track in tracks {
                if ctx.cancelled.load(Ordering::Acquire){return Ok(Change::Cancelled);}
                let file=format!("track-{}.wav",track+1);
                let path=directory.path().join(&file);
                if !path.metadata().is_ok_and(|s|s.len()>=(end as u64).saturating_mul(8).saturating_add(44)){
                    return Err("An audio stem was truncated. Check available space.".into());
                }
                let &(label, kind) = rows.get(&(u64::from(track) + 2)).ok_or("Missing audio row.")?;
                let (role,clean)=mix.buses.get(&track).map_or((kind,false),|(r,c)|(r.as_str(),*c));
                lanes.push(serde_json::json!({"file":file,"track":track,"name":label,"role":role,"highpass_80hz":clean}));
            }
            let metadata=serde_json::json!({"version":1,"revision":ctx.revision,"sample_rate":48000,
                "format":"pcm_f32le","layout":"stereo FL FR","first_sample":0,"samples":end,"stems":lanes,
                "recombine":"Sum every WAV once at unity from sample 0. Cleanup, mute, solo, volume, pan, fades and narration ducking are printed. Hard clip the final sum once at +/-1 before encoding. Do not normalize or limit individual stems."});
            std::fs::write(directory.path().join("mix.json"),metadata.to_string()).map_err(|_|"Cannot save stem metadata.")?;
            if ctx.cancelled.load(Ordering::Acquire){return Ok(Change::Cancelled);}
            if !credits.is_empty() {
                use std::io::Write;
                std::fs::File::create_new(directory.path().join("asset-credits.txt"))
                    .and_then(|mut file| file.write_all(&credits).and_then(|_| file.sync_all()))
                    .map_err(|_| "Cannot save the separate asset credits for these stems.")?;
                if ctx.cancelled.load(Ordering::Acquire) {return Ok(Change::Cancelled);}
            }
            Ok(Change::Stems(directory.keep(), !credits.is_empty()))
        }).await.map_err(|_|"Audio stem export stopped.")?;
    }
    let job = match job {
        Job::Layout { mut session, raw, size, select, reflow, caption, destination } => {
            let worker=context.clone();
            tokio::task::spawn_blocking(move || -> Result<Job,String> {
                if worker.cancelled.load(Ordering::Acquire) {return Err("Layout cancelled.".into());}
                let cuts=session.splices.as_deref().cloned().or_else(||raw.map(|p|vec![p]))
                    .ok_or("Choose a recording first.")?;
                if let Some(size) = size {
                    let book=Arc::make_mut(&mut session.layouts_v1);
                    let prior=if book.size==[0;2]{[1920,1080]}else{book.size};
                    let mut current=CompositionLayout {variant:book.variant,
                        camera:std::mem::take(&mut book.camera),
                        delivery:book.delivery.take(),size:prior,caption:book.caption,
                        frame:session.frame_recipe.take(),poses:Arc::unwrap_or_clone(session.poses),
                        focus:Arc::unwrap_or_clone(session.focus)
                    };
                    for p in cuts.iter().filter(|p|p.lanes==4) {
                        if worker.cancelled.load(Ordering::Acquire) {return Err("Layout cancelled.".into());}
                        current.poses.entry(p.id).or_insert_with(||{
                            let (x,y,z)=session.scene_placements.get(&p.id).map_or((0.,0.,1.),|(_,x,y,z,_)|(*x as f32/100.,*y as f32/100.,*z as f32/100.));
                            let ratio=session.source_index.get(&p.source).and_then(|&i|session.items.get(i))
                                .filter(|a|a.height>0).map_or(1.,|a|a.width as f32*prior[1] as f32/(prior[0] as f32*a.height as f32));
                            let (w,h)=(z*ratio.min(1.),z*ratio.recip().min(1.));
                            CanvasPose{rect:[0.5+x-w/2.,0.5+y-h/2.,w,h],z:p.track.unwrap_or_default() as i32,..Default::default()}
                        });
                    }
                    let mut next=if let Some(i)=select {
                        // Earlier layout books have no IDs. Allocate once on first switch.
                        let mut last=book.saved.iter().map(|s|s.variant).max().unwrap_or(0).max(book.variant);
                        for layout in &mut book.saved {
                            if layout.variant==0 && book.variant==0 {
                                last=last.checked_add(1).ok_or("No layout ID available.")?;
                                layout.variant=last;
                            }
                        }
                        let saved=book.saved.get_mut(i).ok_or("The selected layout changed.")?;
                        let mut next=std::mem::replace(saved,current);
                        for (&id,p) in &saved.poses {
                            if let Some(n)=next.poses.get_mut(&id) {
                                n.card.clone_from(&p.card);
                                n.entrance_sound=p.entrance_sound;
                            } else {next.poses.insert(id,p.clone());}
                        }
                        next
                    }else if let Some(position)=caption {
                        current.caption=position;
                        current
                    }else if destination.as_ref().is_some_and(|(copy,_)|!*copy)
                        && current.delivery.is_some() && current.size==size && !reflow {
                        current
                    }else{
                        let mut next=creator_graphics::cc_102::derive_aspect_variant(&worker,&current,size,reflow)
                            .map_err(|e|match e {
                                Failure::Cancelled(_)=>"Layout cancelled.",
                                _=>"Use even dimensions between 16 and 8192."
                            })?;
                        if destination.as_ref().is_none_or(|(copy,_)|*copy) || current.delivery.is_none(){
                            next.variant=book.saved.iter().map(|s|s.variant).max().unwrap_or(0).max(current.variant)
                                .checked_add(1).ok_or("No layout ID available.")?;
                            book.saved.push(current);
                        }
                        next
                    };
                    if let Some((_,draft))=destination {next.delivery=Some(draft);}
                    book.variant=next.variant;
                    book.camera=next.camera;
                    book.delivery=next.delivery;
                    book.size=next.size;
                    book.caption=next.caption;
                    session.frame_recipe=next.frame;
                    session.poses=Arc::new(next.poses);
                    session.focus=Arc::new(next.focus);
                }
                Ok(Job::Splices(session,cuts,None,Vec::new()))
            }).await.map_err(|_|"Layout worker stopped.")??
        }
        Job::Restore(active, version) => {
            let worker = context.clone();
            let preservation = tokio::task::spawn_blocking(move || history::prepare_restore(worker.as_ref(), active, version))
                .await.map_err(|_| "Version preservation was interrupted. Your active project was kept.".to_owned())??;
            let result = Box::pin(handle(Job::OpenSnapshot(preservation.selected.packet.clone()), context.clone(), dialog, None)).await?;
            let Change::Reopened(restored) = result else {
                return Err("The historical packet could not be completely opened. Your active project was kept.".into());
            };
            return tokio::task::spawn_blocking(move || history::finish_restore(context.as_ref(), restored, &preservation).map(Change::Restored))
                .await.map_err(|_| "Version restoration was interrupted. Your previous work remains preserved.".to_owned())?;
        }
        job => job,
    };
    let (job, retime) = match job {
        Job::Retime(active, raw, track, speed, interval) => (
            Job::Splices(active, Vec::new(), None, Vec::new()), Some((raw, track, speed, interval))
        ),
        other => (other, None),
    };
    // CC-156. A render stays temporary until the user explicitly places it.
    // Publish by digest without overwriting prior verified edits.
    let mut scene_movie=None;
    let mut scene_progress=None;
    let mut replace_scene=None;
    let mut transform=([0,0],100,None);
    let job=match job {
        Job::SceneClip(mut active,movie,overlay,at,replace,placement,progress)=>{
            scene_progress=Some(progress.clone());
            // CC-85 / CC-156. A standalone movie is a normal video occurrence.
            // Only an explicit overlay has a target and an editable transform.
            let track=if replace.is_some() { 0 } else {
                if overlay != placement.2.is_some() { return Err("Choose the animation destination again.".into()); }
                if overlay { transform=placement; }
                let track=active.audio_rows.checked_add(2).ok_or("Cannot allocate an animation layer.")?;
                active.audio_rows+=1;
                let role=if overlay {"Graphics"} else {"Video"};
                Arc::make_mut(&mut active.track_types).insert(track,role.into());
                track
            };
            replace_scene=replace;
            if active.project.is_none_or(|p|p.0!=movie.project || (replace.is_some() && p.1!=movie.binding.source_revision)) ||
                active.animation.as_deref()!=Some(&movie.binding.sources) {
                return Err("Project changed. Render again.".into());
            }
            let render=movie.clone();
            let workspace=active.workspace.clone().ok_or("Open the project before placing an animation.")?;
            let worker=context.clone();
            let path=tokio::task::spawn_blocking(move||->Result<PathBuf,String>{
                use sha2::{Sha256,Digest as _};
                use std::io::{Read,Write};
                // Use the existing private recovery namespace. A packet or
                // interrupted session can reopen this output without granting
                // access to any host paths supplied by a saved project.
                let mut dir=workspace.path().to_owned();
                for part in ["ccp-assets-animations","media"] {
                    dir.push(part);
                    if let Err(e)=std::fs::create_dir(&dir) && e.kind()!=std::io::ErrorKind::AlreadyExists {
                        return Err("Cannot create managed animation media.".into());
                    }
                    let meta=dir.symlink_metadata().map_err(|_|"Cannot check animation storage.")?;
                    if !meta.is_dir() || dir.canonicalize().ok().as_ref()!=Some(&dir) {
                        return Err("Unsafe animation storage location.".into());
                    }
                    #[cfg(windows)] {
                        use std::os::windows::fs::MetadataExt;
                        if meta.file_attributes() & 0x400 != 0 {return Err("Unsafe animation storage location.".into());}
                    }
                }
                let mut temp=tempfile::NamedTempFile::new_in(&dir).map_err(|_|"Cannot create animation media.")?;
                let mut file=std::fs::File::open(render.staging.path().join("scene.mov")).map_err(|_|"Animation preview expired.")?;
                let mut sha=Sha256::new();
                let mut block=vec![0u8;262144];
                let total=file.metadata().map(|m|m.len()).unwrap_or(0);
                let mut copied=0u64;
                loop {
                    if worker.cancelled.load(std::sync::atomic::Ordering::Acquire){return Err("Placement stopped.".into());}
                    let n=file.read(&mut block).map_err(|_|"Cannot read the rendered movie.")?;
                    if n==0{break;}
                    sha.update(&block[..n]);
                    temp.write_all(&block[..n]).map_err(|_|"Insufficient space for animation.")?;
                    copied+=n as u64;
                    if let Ok(mut p)=progress.try_lock() {p.copied=Some((copied,total));}
                }
                if let Ok(mut p)=progress.lock() {p.phase="Checking the saved movie";p.copied=None;}
                let digest=sha.finalize();
                if digest[..]!=render.binding.output_digest {return Err("Preview changed. Render again.".into());}
                let path=dir.join(format!("Animation-{digest:x}.mov"));
                if path.symlink_metadata().is_ok_and(|meta|!meta.is_file()){
                    return Err("Invalid animation media path.".into());
                }
                if !path.exists(){
                    temp.as_file().sync_all().map_err(|_|"Cannot flush animation media.")?;
                    temp.persist_noclobber(&path).map_err(|_|"Cannot save animation media.")?;
                }
                Ok(path)
            }).await.map_err(|_|"Placement interrupted.")??;
            scene_movie=Some(movie);
            Job::Layer(active,if overlay{4}else{1},track,at,None,Some(path))
        }
        other=>other,
    };
    let mut card_edit=None;
    let job=match job {
        Job::Layer(mut active,4,row,at,end,None) if active.new_card.is_some()=>{
            let (id,card)=active.new_card.take().unwrap();
            let source=if let Some(digest)=card.thumbnail {
                let a=active.items.iter().find(|a|a.source_id==Some(digest) && a.inspected && a.unavailable.is_none()
                    && a.identity.is_some_and(|v|active.approved.get(&a.path)==Some(&v))).ok_or("Reconnect the graphic thumbnail first.")?;
                Some((a.path.clone(),digest))
            }else{None};
            card_edit=Some((id,card.clone()));
            let worker=context.clone();
            let path=tokio::task::spawn_blocking(move||->Result<PathBuf,String>{
                use iced_tiny_skia::graphics::text::cosmic_text::{FontSystem,SwashCache,Buffer,Metrics,Attrs,Shaping,Color,Wrap};
                let (svg,[x,y,width,height])=creator_graphics::cc_099::instantiate_graphic_group(&worker,&card).map_err(|_|"Invalid graphic.")?;
                let tree=resvg::usvg::Tree::from_data(svg.as_bytes(),&Default::default()).map_err(|_|"Invalid shape.")?;
                let mut pixels=tiny_skia::Pixmap::new(1200,360).ok_or("Cannot allocate graphic.")?;
                resvg::render(&tree,Default::default(),&mut pixels.as_mut());
                // CC-99. Only the graphics worker owns this font database.
                // Reuse font discovery and glyphs across edits; never lock the
                // renderer's font system, or hold this lock over image I/O.
                static TEXT: std::sync::LazyLock<std::sync::Mutex<(FontSystem,SwashCache)>> =
                    std::sync::LazyLock::new(|| std::sync::Mutex::new((FontSystem::new(),SwashCache::new())));
                let split=card.kind=="Split comparison";
                let mut out=image::RgbaImage::from_raw(1200,360,pixels.take()).ok_or("Missing graphic.")?;
                for pixel in out.pixels_mut(){let a=pixel[3];if a>0 {for i in 0..3{pixel[i]=(u16::from(pixel[i])*255/u16::from(a)) as u8;}}}
                if let Some((path,digest))=source {
                    let data=std::fs::read(path).map_err(|_|"Missing thumbnail.")?;
                    if <[u8;32]>::from(Sha256::digest(&data))!=digest {return Err("Thumbnail changed. Reconnect it.".into());}
                    let img=image::load_from_memory(&data).map_err(|_|"Use a PNG or JPEG thumbnail.")?;
                    let thumb=if card.fill {img.resize_to_fill(300,300,image::imageops::FilterType::Triangle)}else{img.thumbnail(300,300)};
                    image::imageops::overlay(&mut out,&thumb.to_rgba8(),i64::from((360-thumb.width())/2),i64::from((360-thumb.height())/2));
                }
                if !card.title.is_empty() || !card.detail.is_empty() {
                    let mut text_state=TEXT.lock().map_err(|_|"Cannot access the graphics fonts.")?;
                    let (fonts,cache)=&mut *text_state;
                    for (idx,label) in [&card.title,&card.detail].into_iter().enumerate() {
                        if worker.cancelled.load(std::sync::atomic::Ordering::Acquire){return Err("Graphic cancelled.".into());}
                        if label.is_empty(){continue;}
                        let line=if split || idx==0{64.}else{40.};
                        let mut text=Buffer::new(fonts,Metrics::new(line*0.76,line));
                        text.set_size(fonts,Some(width as f32),None);
                        text.set_wrap(fonts,Wrap::WordOrGlyph);
                        text.set_text(fonts,label,Attrs::new(),Shaping::Advanced);
                        text.shape_until_scroll(fonts,false);
                        let space=if split || card.detail.is_empty(){height}else if idx==0{height*2/3}else{height/3};
                        let mut lines=0.;
                        if text.layout_runs().any(|r|{
                            lines+=line;
                            lines>space as f32 || r.line_w>width as f32 || r.glyphs.iter().any(|g|g.glyph_id==0)
                        }){
                            return Err("Text overflow or missing glyph. Shorten the wording, reduce padding or choose supported characters. No changes saved.".into());
                        }
                        let ox=if split && idx==1{x+width+40}else{x};
                        let oy=y+if !split && idx==1{height*2/3}else{0}+(space-lines as u32)/2;
                        text.draw(fonts,cache,Color::rgb(255,255,255),|dx,dy,w,h,c|{
                            use image::Pixel;
                            for yy in 0..h{for xx in 0..w{
                                if let Some(pixel)=out.get_pixel_mut_checked((ox as i32+dx+xx as i32) as u32,(oy as i32+dy+yy as i32) as u32){
                                    pixel.blend(&image::Rgba(c.as_rgba()));
                                }
                            }}
                        });
                    }
                    if cache.image_cache.len()>512 { *cache=SwashCache::new(); }
                }
                let dir=creator_resources::Settings::path()?.parent().ok_or("No profile.")?.join("graphics");
                std::fs::create_dir_all(&dir).map_err(|_|"Cannot create graphics folder.")?;
                if !dir.symlink_metadata().is_ok_and(|m|m.is_dir()){return Err("Invalid graphics directory.".into());}
                let mut file=tempfile::Builder::new().suffix(".png").tempfile_in(dir).map_err(|_|"Cannot create graphic.")?;
                out.write_to(&mut file,image::ImageOutputFormat::Png).map_err(|_|"Cannot write graphic.")?;
                Ok(file.keep().map_err(|_|"Cannot retain graphic.")?.1)
            }).await.map_err(|_|"Graphic creation interrupted.")??;
            Job::Layer(active,4,row,at,end,Some(path))
        }
        j=>j
    };
    let (job, placement) = match job {
        Job::Layer(active, lanes, track, at, end, path) => {
            let kind = match lanes {
                1 => "video",
                2 => "audio",
                4 => "image",
                _ => return Err("Choose one timeline row.".into()),
            };
            let job = match path {
                Some(file) => Job::Import(Some(vec![file]), active),
                None if lanes==4 && active.layouts_v1.parallax.values().any(|order|order.contains(&track)) =>
                    Job::Import(None,active),
                None => Job::Upload(kind, active),
            };
            (job, Some((lanes, track, at, end)))
        }
        other => (other, None),
    };
    // CC-61.08/.12. Only the explicit sample command can materialize
    // this bundled source. Reuse the private project and verified import
    // transaction so a cancelled or failed sample never replaces a session.
    const SAMPLE: &[u8] = include_bytes!("../../../docs/media/hd.mp4");
    // CC-61. The bundled bytes are immutable. Hash them once on the
    // blocking executor and still verify each imported file independently.
    static SAMPLE_DIGEST: std::sync::LazyLock<sha2::digest::Output<Sha256>> =
        std::sync::LazyLock::new(|| Sha256::digest(SAMPLE));
    let sample = matches!(job, Job::Sample);
    let (job, take) = match job {
        Job::Sample => {
            let path = tokio::task::spawn_blocking(|| -> Result<PathBuf, String> {
                use std::io::Write;
                let data = SAMPLE;
                let path = creator_resources::Settings::path()?
                    .with_file_name(format!("Sample-{:x}.mp4", *SAMPLE_DIGEST));
                let directory = path.parent().ok_or("No local sample directory.")?;
                std::fs::create_dir_all(directory).map_err(|_| "Cannot access the sample directory.")?;
                if !path.try_exists().map_err(|_| "Cannot check the sample.")? {
                    let mut temp = tempfile::NamedTempFile::new_in(directory)
                        .map_err(|_| "Cannot create the sample.")?;
                    temp.write_all(data).and_then(|_| temp.as_file().sync_all())
                        .map_err(|_| "Cannot write the sample.")?;
                    if let Err(err) = temp.persist_noclobber(&path)
                        && err.error.kind() != std::io::ErrorKind::AlreadyExists
                    {
                        return Err("Cannot save the sample.".into());
                    }
                }
                if !path.symlink_metadata().is_ok_and(|meta| meta.is_file() && meta.len() == data.len() as u64)
                {
                    return Err("The sample changed. Your current project is still open.".into());
                }
                Ok(path)
            }).await.map_err(|_| "Sample preparation interrupted.")??;
            (Job::Import(Some(vec![path]), Session::default()), true)
        }
        Job::Take(path, active) => (Job::Import(Some(vec![path]), active), true),
        other => (other, false),
    };
    let restoring = matches!(job, Job::OpenSnapshot(_));
    let mut draft_directory = None;
    let f = dialog.clone();
    #[cfg(target_os = "macos")]
    let panel_access = std::sync::Mutex::new(Vec::new());
    #[cfg(target_os = "macos")]
    let selecting_folder = matches!(job, Job::RelinkFolder(_));
    let pick = |h: rfd::FileHandle| {
        #[cfg(target_os = "macos")]
        if let Some(scope) = creator_resources::file_access::picked(h.path(), selecting_folder) {
            panel_access.lock().unwrap_or_else(|e| e.into_inner()).push(scope);
        }
        h.path().to_owned()
    };
    // CC-84. Filters are hints only. Ogg and WebM can carry either medium.
    // CC-84. Case-sensitive native pickers need camera-style uppercase
    // extensions too. The probe always checks the file contents.
    let video = [
        "mov", "qt", "moov", "qtvr", "mp4", "mp4v", "mpg4", "mpeg4", "m4v", "m4s", "ismv",
        "3gp", "3g2", "3gp2", "3gpp", "3gpp2", "mj2", "mjp2", "f4v", "lrv", "insv",
        "mkv", "mk3d", "webm", "avi", "divx", "xvid", "amv", "wmv", "asf", "dvr-ms", "wtv",
        "mpeg", "mpg", "mpe", "mpv", "mpv2", "m1v", "m2v", "m2p", "vob", "evo", "vro",
        "mts", "m2ts", "ts", "m2t", "mpegts", "trp", "mod", "tod", "rec",
        "mxf", "dv", "dif", "dvstream", "gxf", "nut", "y4m", "ivf", "dnxhd", "dnxhr",
        "mjpeg", "mjpg", "mjpg2", "h261", "h263", "h264", "264", "avc", "h265", "265",
        "hevc", "h266", "266", "vvc", "av1", "obu", "vc1", "drc", "avs2", "avs3", "apv",
        "ogg", "ogv", "ogx", "flv", "kux", "rm", "rmvb", "rv", "ivr", "swf", "nsv", "nuv",
        "cine", "dav", "ifv", "ser", "lxf", "r3d", "vivo", "viv", "fli", "flc", "smk",
        "bik", "bk2", "4xm", "anm", "cpk", "dxa", "gdv", "roq", "rpl", "thp", "vmd", "xmv",
    ];
    let upper = video.map(|ext| ext.to_ascii_uppercase());
    let video = video.into_iter().chain(upper.iter().map(String::as_str)).collect::<Vec<_>>();
    let audio = &["mp3", "mp2", "mp1", "wav", "wave", "bwf", "w64", "aac", "adts", "latm", "loas", "flac", "ogg", "oga", "ogx", "opus", "spx", "m4a", "m4b", "m4r", "aif", "aiff", "aifc", "alac", "wma", "asf", "mka", "weba", "webm", "caf", "au", "snd", "amr", "awb", "ac3", "eac3", "ec3", "ac4", "dts", "dtshd", "thd", "truehd", "mlp", "ape", "wv", "tak", "tta", "shn", "mpc", "ra", "rm", "dsf", "oma", "voc", "qcp", "gsm", "3ga", "3gp", "mpa", "aax", "xwma", "sox"];
    let images = &["png", "jpg", "jpeg", "webp", "gif", "svg", "tif", "tiff", "bmp", "avif", "heic", "heif",
        "apng", "ico", "dds", "dpx", "exr", "hdr", "j2k", "jp2", "jls", "jxl", "jxs",
        "pam", "pbm", "pcx", "pfm", "pgm", "pgx", "phm", "ppm", "pnm", "psd", "qoi",
        "sgi", "ras", "xbm", "xpm", "xwd", "tga", "fits", "fit", "cr2", "cr3", "raf", "orf", "rw2"];
    let mut picked = Vec::new();
    let mut choose = |files: Vec<rfd::FileHandle>| {
        picked = files.into_iter().map(pick).collect();
        picked.first().cloned()
    };
    let target = match &job {
        Job::Sample | Job::Stems(_) | Job::SceneClip(..) | Job::Layer(..) | Job::Retime(..) | Job::Layout { .. } => unreachable!(),
        Job::Import(Some(files), _) => {
            picked.clone_from(files);
            picked.first().cloned()
        }
        Job::Take(path, ..) => Some(path.clone()),
        Job::Import(None, _) => f
            .set_title(crate::ui::translate("Import Media").as_ref())
            .add_filter("Media", &[video.as_slice(), audio.as_slice(), images.as_slice()].concat())
            .add_filter("All files", &["*"])
            .pick_files()
            .await
            .and_then(&mut choose),
        Job::Upload(kind, _) => match *kind {
            "video" => f.set_title(crate::ui::translate("Upload Video").as_ref()).add_filter("Video", &video),
            "audio" => f.set_title(crate::ui::translate("Upload Sound File").as_ref()).add_filter("Sound", audio),
            "image" => f.set_title(crate::ui::translate("Upload Image").as_ref()).add_filter("Image", images),
            _ => return Err("Unknown media upload type.".into()),
        }.add_filter("All files", &["*"]).pick_files().await.and_then(&mut choose),
        Job::SaveAs(active) => {
            let name = active.document.as_ref().or(active.file.as_ref())
                .and_then(|path| path.file_stem()).and_then(|name| name.to_str())
                .map_or_else(|| "Untitled project.ccpro".to_owned(), |name| format!("{name} copy.ccpro"));
            f.set_title(crate::ui::translate("Save Project As").as_ref())
                .set_file_name(name)
                .add_filter("Content Creator Pro project", &["ccpro"])
                .save_file().await.map(pick)
        }
        Job::Open => f
            .set_title(crate::ui::translate("Open Project").as_ref())
            .add_filter("Content Creator Pro", &["ccpro", "ccp", "ccplist", "ccpbundle"])
            .add_filter("Version 1 project", &["json", "JSON"])
            .pick_file()
            .await
            .map(pick),
        Job::OpenPath(path) => Some(path.clone()),
        Job::OpenSnapshot(path) => Some(path.clone()),
        Job::Save(active) if active.document.is_some() => active.document.clone(),
        Job::AutoSave(active) if active.document.is_some() => active.document.clone(),
        Job::AutoSave(_) => {
            let folder = tokio::task::spawn_blocking(|| -> Result<tempfile::TempDir, String> {
                let settings = creator_resources::Settings::path()?;
                let root = settings.parent().ok_or("No application data directory is configured.")?.join("projects");
                let mut builder = std::fs::DirBuilder::new();
                builder.recursive(true);
                #[cfg(unix)]
                {
                    use std::os::unix::fs::DirBuilderExt;
                    builder.mode(0o700);
                }
                builder.create(&root).map_err(|_| "Cannot create the automatic project directory.")?;
                if !root.symlink_metadata().is_ok_and(|metadata| metadata.is_dir()) {
                    return Err("The automatic project directory is not a regular directory.".into());
                }
                let mut builder = tempfile::Builder::new();
                builder.prefix("project-");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    builder.permissions(std::fs::Permissions::from_mode(0o700));
                }
                builder.tempdir_in(root).map_err(|_| "Cannot create an automatic project file.".into())
            }).await.map_err(|_| "Automatic project creation was interrupted.".to_owned())??;
            let path = folder.path().join("Untitled project.ccpro");
            draft_directory = Some(folder);
            Some(path)
        }
        Job::SceneRevision(active, _) | Job::DeleteMedia(active, _) | Job::Splices(active, ..) | Job::Snapshot(active, _) | Job::History(active) => Some(active.file.clone().unwrap_or_else(|| PathBuf::from("."))),
        Job::Restore(..) => return Err("Invalid nested version restore.".into()),
        Job::Undo(active) | Job::Redo(active) => active.file.clone(),
        Job::Locate(_, _) => f.set_title(crate::ui::translate("Locate Original").as_ref()).pick_file().await.map(pick),
        Job::RelinkFolder(_) => f.set_title(crate::ui::translate("Relink Folder").as_ref()).pick_folder().await.map(pick),
        Job::ApplyRelink(active, _) => active.file.clone(),
        Job::Consolidate(_, _) => f
            .set_title(crate::ui::translate("Save Portable Project").as_ref())
            .set_file_name("Project.ccpbundle")
            .add_filter("Portable project", &["ccpbundle"])
            .save_file()
            .await
            .map(pick),
        Job::ResolvePortable(review) => Some(review.bundle.0.clone()),
        Job::Save(_) | Job::New => f
            .set_title(crate::ui::translate("Save New Project").as_ref())
            .set_file_name("Untitled project.ccpro")
            .add_filter("Content Creator Pro project", &["ccpro"])
            .save_file()
            .await
            .map(pick),
    };
    let Some(mut path) = target else {
        return Ok(Change::Cancelled);
    };

    let reopening = matches!(job, Job::OpenPath(_));
    // Picker filters are guidance. Validate actual probed content so a valid
    // renamed file never needs a manual conversion merely for its suffix.
    let upload_kind = match &job { Job::Upload(kind, _) => Some(*kind), _ => None };
    let job = match job {
        Job::OpenPath(_) | Job::OpenSnapshot(_) => Job::Open,
        Job::Upload(_, active) | Job::Import(_, active) if placement.is_some() || picked.len() > 1 =>
            Job::Splices(active, Vec::new(), None, Vec::new()),
        Job::Upload(kind, active) => {
            if !matches!(kind, "video" | "audio" | "image") { return Err("Unknown media upload type.".into()); }
            Job::Import(Some(vec![path.clone()]), active)
        }
        other => other,
    };

    // CC-36. Pick a fresh project destination before staging the portable
    // document. Cancelling either picker leaves the live project untouched.
    let portable_destination = if matches!(job, Job::Open)
        && path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ccpbundle"))
    {
        let Some(destination) = dialog.clone()
            .set_title(crate::ui::translate("Reopen Portable Project As").as_ref())
            .set_file_name("Restored.ccp")
            .add_filter("Content Creator Pro project", &["ccp"])
            .save_file()
            .await
            .map(pick)
        else {
            return Ok(Change::Cancelled);
        };
        Some(destination)
    } else if let Job::ResolvePortable(review) = &job {
        review.destination.clone()
    } else {
        None
    };
    let migration_dialog = dialog.clone();
    let supplied_originals = if matches!(&job, Job::ResolvePortable(r) if r.destination.is_some()) {
        let Some(files) = dialog
            .set_title(crate::ui::translate("Choose Required Originals").as_ref())
            .pick_files()
            .await
        else {
            return Ok(Change::Cancelled);
        };
        files.into_iter().map(pick).collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    // CC-32 / CC-36. A single save-panel URL does not cover SQLite sidecars,
    // sibling staging files or atomic replacement. Ask only for the exact
    // destination directory and never open a picker from an automatic save.
    let folder_grant = if sandboxed() {
        let destination = match &job {
            Job::Save(_) | Job::SaveAs(_) | Job::AutoSave(_) | Job::New
            | Job::Consolidate(..) => Some(&path),
            Job::Open if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccp")) => Some(&path),
            _ => portable_destination.as_ref(),
        };
        if let Some(parent) = destination.and_then(|p| p.parent()).map(PathBuf::from) {
            let folder = parent.clone();
            let grants = match &job {
                Job::Save(s) | Job::SaveAs(s) | Job::AutoSave(s) | Job::Consolidate(s, _) => s.grants.clone(),
                Job::ResolvePortable(review) => review.grants.clone(),
                _ => Grants::default(),
            };
            let (grants, existing) = tokio::task::spawn_blocking(move || {
                let mut grants = grants;
                let authorized = grants.authorize(&folder, Kind::Folder, false).is_ok();
                (grants, authorized)
            }).await.map_err(|_| "Cannot check project folder access.")?;
            if existing {
                Some((grants, None))
            } else {
                if matches!(job, Job::AutoSave(_)) {
                    return Err("Select Save and approve the project folder to resume automatic saves.".into());
                }
                let Some(folder) = migration_dialog.clone().set_directory(&parent)
                    .set_title("Select this project folder to allow safe saves and recovery")
                    .pick_folder().await else { return Ok(Change::Cancelled) };
                #[cfg(target_os = "macos")]
                if let Some(scope) = creator_resources::file_access::picked(folder.path(), true) {
                    panel_access.lock().unwrap_or_else(|e| e.into_inner()).push(scope);
                }
                if folder.path() != parent {
                    return Err("Select the same folder as the project.".into());
                }
                Some((grants, Some(parent)))
            }
        } else { None }
    } else { None };

    let reply = tokio::task::spawn_blocking(move || {
        #[cfg(target_os = "macos")]
        let _panel_access = panel_access;
        let ctx = context.as_ref();
        let check = || {
            if ctx.cancelled.load(Ordering::Acquire) {
                Err("Project action cancelled.".to_owned())
            } else {
                Ok(())
            }
        };
        check()?;
        let mut active = match &job {
            Job::Sample | Job::Stems(_) | Job::SceneClip(..) | Job::Layer(..) | Job::Retime(..) | Job::Layout { .. } => unreachable!(),
            Job::Import(_, s) | Job::Take(_, s) | Job::Upload(_, s) | Job::Save(s) | Job::SaveAs(s) | Job::AutoSave(s)
            | Job::Snapshot(s, _) | Job::History(s) | Job::Restore(s, _)
            | Job::SceneRevision(s, _) | Job::DeleteMedia(s, _) | Job::Splices(s, ..) | Job::Undo(s) | Job::Redo(s)
            | Job::Locate(s, _) | Job::RelinkFolder(s) | Job::ApplyRelink(s, _)
            | Job::Consolidate(s, _) => s.clone(),
            Job::Open | Job::OpenPath(_) | Job::OpenSnapshot(_) | Job::New | Job::ResolvePortable(_) => Session::default(),
        };
        if sandboxed() {
            if let Some((grants, selected)) = folder_grant {
                active.grants = grants;
                if let Some(parent) = selected {
                    active.grants.authorize(&parent, Kind::Folder, true)?;
                }
            } else if let Job::ResolvePortable(review) = &job {
                active.grants = review.grants.clone();
            }
            match &job {
                Job::Open if !restoring => {
                    // Finder may already have granted an open event. Never
                    // require a metadata read before trying the saved scope.
                    if !reopening || active.grants.authorize(&path, Kind::Document, false).is_err() {
                        active.grants.authorize(&path, Kind::Document, true)?;
                    }
                }
                Job::Locate(..) => active.grants.authorize(&path, Kind::Media, true)?,
                Job::RelinkFolder(_) => active.grants.authorize(&path, Kind::MediaFolder, true)?,
                Job::ApplyRelink(_, review) => active.grants = review.grants.clone(),
                _ => {}
            }
            for file in picked.iter().chain(&supplied_originals) {
                check()?;
                // A Library checkout may reuse a previously selected source.
                if active.grants.authorize(file, Kind::Media, false).is_err() {
                    active.grants.authorize(file, Kind::Media, true)?;
                }
            }
        }
        // CC-33 / CC-50. Read only an explicit picker or drop and the
        // authorized sources of an unsaved workspace, never stored paths.
        let count = picked.len().max(1);
        let verified_source = |path: &Path, previous: Option<&Asset>| -> Result<Asset, String> {
            check()?;
            if previous.is_some_and(|a| !a.inspected || a.identity.is_none() || a.path != path) {
                return Err("Select this original before creating a project.".into());
            }
            let unreadable = "Cannot read the selected media. Check the original and retry.";
            let before = path.metadata().map_err(|_| unreadable)?;
            if !before.is_file() || before.len() == 0 {
                return Err(unreadable.into());
            }
            let meter = progress.as_ref().filter(|_| previous.is_none());
            if let Some(meter) = meter && let Ok(mut info) = meter.lock() {
                *info = ImportProgress {
                    name: path.file_name().unwrap_or_default().to_string_lossy().into_owned(),
                    ordinal: info.ordinal + 1,
                    count,
                    size: before.len(),
                    started: Some(std::time::Instant::now()),
                    ..Default::default()
                };
            }
            let probe = || -> Result<Asset, String> {
                let asset = match previous {
                    Some(a) => a.clone(),
                    None => {
                        let Change::Imported(a, _) = inspect(path.to_owned())? else {
                            return Err(unreadable.into());
                        };
                        a
                    }
                };
                if let Some(kind) = upload_kind && previous.is_none() {
                    let image = creator_probe::is_still(&asset.format) || matches!(asset.format.as_str(), "GIF" | "APNG" | "WEBP-ANIM");
                    let matches = match kind {
                        "image" => image,
                        "video" => !creator_probe::is_still(&asset.format) && asset.width > 0,
                        "audio" => asset.streams.iter().any(|s| s.kind == "audio") && (placement.is_some() || asset.width == 0),
                        _ => false,
                    };
                    if !matches { return Err("The selected file's actual media type does not match this upload action. Your project was kept.".into()); }
                }
                Ok(asset)
            };
            // CC-84. Overlap independent decode validation and streaming I/O.
            // Keep hash order deterministic and stay within the CPU preference.
            static INGEST: std::sync::OnceLock<Option<rayon::ThreadPool>> = std::sync::OnceLock::new();
            let pool = if previous.is_none()
                && before.len() >= 1024 * 1024
                && creator_resources::Hardware::detect()
                    .budget(&creator_resources::Settings::load().unwrap_or_default())
                    .threads
                    >= 2
            {
                INGEST
                    .get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(2).build().ok())
                    .as_ref()
            } else {
                None
            };
            let mut inspected = None;
            let media = creator_timeline::cc_084::probe_imported_media(
                ctx, path, previous.and_then(|a| a.identity.map(|pair|pair.0)), pool,
                |bytes| {
                    if let Some(meter) = meter && let Ok(mut info) = meter.try_lock() {
                        info.bytes = bytes;
                    }
                },
                || {
                    let result = inspected.insert(probe());
                    let a = result.as_ref().map_err(|_| Failure::Invalid("CC-84"))?;
                    Ok(creator_probe::MediaInfo {
                        duration_ms: a.duration_ms, width: a.width, height: a.height,
                        format: a.format.clone(), streams: a.streams.clone(),
                    })
                },
            );
            check()?;
            let mut asset = inspected.ok_or(unreadable)??;
            let (media, mut file) = media.map_err(|_| "Cannot verify the original. Check whether it changed during import.")?;
            let identity = (media.original.sha256, media.original.bytes);
            if sample && identity != ((*SAMPLE_DIGEST).into(), SAMPLE.len() as u64) {
                return Err("The sample changed. Your current project is still open.".into());
            }
            if asset.identity.is_some_and(|stored| stored != identity) {
                return Err("An imported source changed. Import that file again before saving.".into());
            }
            asset.identity = Some(identity);
            asset.source_id = Some(asset.source_id.unwrap_or(identity.0));
            asset.sampled_sha256 = media.sampled_sha256;
            asset.unavailable = None;
            if previous.is_none()
                && let Ok(mut memo) = INSPECTED.lock()
            {
                memo.retain(|(id, _)| *id != identity);
                memo.truncate(31);
                memo.push_front((
                    identity,
                    creator_probe::MediaInfo {
                        duration_ms: asset.duration_ms,
                        width: asset.width,
                        height: asset.height,
                        format: asset.format.clone(),
                        streams: asset.streams.clone(),
                    },
                ));
            }
            // CC-84 / CC-214. Speculatively index just one approved movie.
            // A miss, timeout or busy pool leaves export's normal probe intact.
            static INDEX: std::sync::Mutex<()> = std::sync::Mutex::new(());
            if let Some(pool) = pool
                && matches!(asset.format.as_str(), "MP4" | "MOV")
                && asset
                    .streams
                    .first()
                    .is_some_and(|s| s.codec == "h264" && s.kind == "video")
                && asset.duration_ms >= 1000
                && creator_delivery::cc_214::TIMING
                    .lock()
                    .is_ok_and(|m| !m.iter().any(|(id, ..)| *id == identity))
                && file.rewind().is_ok()
            {
                let clock = (asset.streams[0].time_base_num, asset.streams[0].time_base_den);
                pool.spawn(move || {
                    let Ok(_permit) = INDEX.try_lock() else {
                        return;
                    };
                    let index = || -> Option<_> {
                        use creator_delivery::cc_214::{capture, tool};
                        let mut command = std::process::Command::new(tool("ffprobe").ok()?);
                        command
                            .stdin(std::process::Stdio::from(file.try_clone().ok()?))
                            .args([
                                "-v",
                                "error",
                                "-threads",
                                "1",
                                "-protocol_whitelist",
                                "fd",
                                "-f",
                                "mov",
                                "-select_streams",
                                "v:0",
                                "-show_entries",
                                "packet=pts,duration,flags",
                                "-of",
                                "csv=p=0",
                                "-i",
                                "fd:",
                            ]);
                        let raw = capture(
                            &TaskContext::default(),
                            command,
                            4 << 20,
                            std::time::Duration::from_secs(8),
                            None,
                        )
                        .ok()?;
                        let after = file.metadata().ok()?;
                        if after.len() != before.len() || after.modified().ok()? != before.modified().ok()? {
                            return None;
                        }
                        let rows = std::str::from_utf8(&raw).ok()?;
                        let count = rows.lines().count();
                        if !(1..=200_000).contains(&count) {
                            return None;
                        }
                        let mut present = vec![false; count];
                        let mut keys = Vec::new();
                        let mut step = 0;
                        for row in rows.lines() {
                            let mut fields = row.split(',');
                            let ticks = fields.next()?.parse::<u64>().ok()?;
                            let duration = fields.next()?.parse::<u64>().ok()?;
                            if step == 0 {
                                step = duration;
                            }
                            if step == 0 || duration != step || ticks % step != 0 {
                                return None;
                            }
                            let frame = usize::try_from(ticks / step).ok()?;
                            if std::mem::replace(present.get_mut(frame)?, true) {
                                return None;
                            }
                            if fields.next()?.starts_with('K') {
                                if keys.len() >= 8192 {
                                    return None;
                                }
                                keys.push(frame as u32);
                            }
                        }
                        keys.sort_unstable();
                        Some((identity, clock, step, count as u64, keys))
                    };
                    if let Some(entry) = index()
                        && let Ok(mut memo) = creator_delivery::cc_214::TIMING.lock()
                    {
                        memo.truncate(15);
                        memo.push_front(entry);
                    }
                });
            }
            Ok(asset)
        };

        // CC-36. Read only the bundle and originals explicitly chosen for
        // this open. Validate stable bytes before handing the grants to storage.
        let hash_file = |path: &Path| -> Result<FileRecord, String> {
            check()?;
            let fail = "A selected file is missing, inaccessible or changed. Choose it again.";
            let before = path.symlink_metadata().map_err(|_| fail)?;
            if !before.is_file() || before.len() == 0 {
                return Err(fail.into());
            }
            let mut options = std::fs::OpenOptions::new();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.custom_flags(0x0020_0000);
            }
            let mut file = options.open(path).map_err(|_| fail)?;
            let stable = |other: &std::fs::Metadata| {
                if !other.is_file() || other.len() != before.len()
                    || other.modified().ok() != before.modified().ok()
                {
                    return false;
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if other.dev() != before.dev() || other.ino() != before.ino()
                        || other.ctime() != before.ctime() || other.ctime_nsec() != before.ctime_nsec()
                    {
                        return false;
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if (other.file_attributes() | before.file_attributes()) & 0x400 != 0
                        || other.creation_time() != before.creation_time()
                    {
                        return false;
                    }
                }
                true
            };
            if !stable(&file.metadata().map_err(|_| fail)?) {
                return Err(fail.into());
            }
            let mut hash = Sha256::new();
            let mut buffer = [0u8; 65_536];
            let mut remaining = before.len();
            while remaining > 0 {
                check()?;
                let count = remaining.min(buffer.len() as u64) as usize;
                file.read_exact(&mut buffer[..count]).map_err(|_| fail)?;
                hash.update(&buffer[..count]);
                remaining -= count as u64;
            }
            if !stable(&file.metadata().map_err(|_| fail)?)
                || !stable(&path.symlink_metadata().map_err(|_| fail)?)
            {
                return Err(fail.into());
            }
            Ok(FileRecord { path: path.to_owned(), sha256: hash.finalize().into(), bytes: before.len() })
        };
        let source = |a: &Asset| -> Result<MediaSource, String> {
            let (sha256, bytes) = a.identity.ok_or("Import this source before saving it.")?;
            Ok(MediaSource {
                id: SourceId(a.source_id.unwrap_or(sha256)),
                display_name: a.display_name.clone().or_else(|| {
                    let name = a.name();
                    (!name.is_empty()).then_some(name)
                }),
                original: FileRecord {
                    path: a.path.clone(),
                    sha256,
                    bytes,
                },
                streams: a.streams.iter().map(|stream| -> Result<StreamDescriptor, String> {
                    Ok(StreamDescriptor {
                        index: stream.index, codec: stream.codec.clone(), device: None,
                        time_base: Rate {
                            numerator: NonZeroU32::new(stream.time_base_den).ok_or("Invalid probed stream time base.")?,
                            denominator: NonZeroU32::new(stream.time_base_num).ok_or("Invalid probed stream time base.")?,
                        },
                        geometry: (stream.width > 0 && stream.height > 0).then_some(Rect {
                            origin: Point { x: 0.0, y: 0.0 }, width: stream.width as f32, height: stream.height as f32,
                        }),
                    })
                }).collect::<Result<Vec<_>, _>>()?,
                metadata: Some(MediaMetadata {
                    format: a.format.clone(),
                    duration_ms: a.duration_ms,
                    width: a.width,
                    height: a.height,
                }),
                sampled_sha256: a.sampled_sha256,
            })
        };
        // CC-32.02 / CC-36. Keep working databases and large extracted media
        // under the application profile, never an OS RAM-backed temp directory.
        let workspace = || -> Result<Arc<Workspace>, String> {
            let settings = creator_resources::Settings::path()?;
            let root = settings.parent().ok_or("No local application directory is configured.")?
                .join("project-workspaces");
            let mut folders = std::fs::DirBuilder::new();
            folders.recursive(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::DirBuilderExt;
                folders.mode(0o700);
            }
            folders.create(&root).map_err(|_| "Cannot create the local project workspace directory.")?;
            let metadata = root.symlink_metadata().map_err(|_| "Cannot inspect the project workspace directory.")?;
            if !metadata.is_dir() {
                return Err("The project workspace directory is not a regular directory.".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.mode() & 0o022 != 0 {
                    return Err("The project workspace directory must not be writable by other users.".into());
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if metadata.file_attributes() & 0x400 != 0 {
                    return Err("The project workspace directory must not redirect to another location.".into());
                }
            }
            let root = root.canonicalize().map_err(|_| "Cannot access the project workspace directory.")?;
            let mut builder = tempfile::Builder::new();
            builder.prefix("ccpro-workspace-");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                builder.permissions(std::fs::Permissions::from_mode(0o700));
            }
            let directory = builder.tempdir_in(root)
                .map_err(|_| "Cannot create the local project workspace. Check free space.")?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let owned = directory.path().symlink_metadata()
                    .map_err(|_| "Cannot inspect the new private workspace.")?;
                if metadata.uid() != owned.uid() {
                    return Err("The project workspace directory must be owned by this user.".into());
                }
            }
            let lease = std::fs::OpenOptions::new().read(true).write(true).create_new(true)
                .open(directory.path().join("workspace.lock"))
                .map_err(|_| "Cannot reserve the project workspace.")?;
            lease.try_lock().map_err(|_| "Cannot lock the project workspace.")?;
            Ok(Arc::new(Workspace {
                directory: directory.keep(), _lease: lease,
                cleanup: std::sync::atomic::AtomicBool::new(true),
            }))
        };
        let bind_workspace = |workspace: &Workspace, recovery: &Recovery| -> Result<(), String> {
            use std::io::Write;
            let manifest = workspace.path().join("recovery.json");
            match manifest.symlink_metadata() {
                Ok(metadata) if !metadata.is_file() => return Err("The recovery record is not a regular file.".into()),
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err("Cannot inspect the recovery record.".into()),
                _ => (),
            }
            let mut staged = tempfile::NamedTempFile::new_in(workspace.path())
                .map_err(|_| "Cannot stage the recovery record.")?;
            serde_json::to_writer(&mut staged, recovery).map_err(|_| "Cannot encode the recovery record.")?;
            staged.flush().map_err(|_| "Cannot finish the recovery record.")?;
            staged.as_file().sync_all().map_err(|_| "Cannot sync the recovery record.")?;
            staged.persist(&manifest).map_err(|_| "Cannot publish the recovery record.")?;
            #[cfg(unix)]
            {
                std::fs::File::open(workspace.path()).and_then(|file| file.sync_all())
                    .map_err(|_| "Cannot sync the project workspace.")?;
                std::fs::File::open(workspace.path().parent().ok_or("Invalid workspace location.")?)
                    .and_then(|file| file.sync_all()).map_err(|_| "Cannot sync the workspace directory.")?;
            }
            Ok(())
        };
        if matches!(job, Job::History(_)) {
            return history::refresh(ctx, active, None).map(Change::History);
        }
        // CC-84/85. Route a verified import through the same atomic placement
        // as a row drop. Preserve the original single-video delivery shortcut.
        let inventory = std::mem::take(&mut active.inventory_only) && placement.is_none() && !take;
        let mut imported_first = None;
        // CC-84. Stage in picker order. Reuse the bounded probe/hash
        // pool per file. No journal or approvals are published on failure.
        let mut additions = Vec::new();
        if picked.len() > 1 || placement.is_some() {
            let mut errors = Vec::new();
            let mut seen = std::collections::BTreeSet::new();
            if picked.is_empty() { picked.push(path.clone()); }
            for file in &picked {
                check()?;
                let label = file.file_name().unwrap_or_default().to_string_lossy();
                match verified_source(file, None) {
                    Ok(asset) if placement.is_none() && active.items.iter().any(|item| {
                        item.identity == asset.identity && (active.splices.is_none() ||
                            active.splices.iter().flat_map(|v|v.iter()).any(|cut| Some(cut.source) == item.source_id))
                    }) => errors.push(format!("{label} · already on the timeline")),
                    Ok(asset) if seen.insert(asset.identity) => additions.push(asset),
                    Ok(_) => errors.push(format!("{label} · duplicate selection")),
                    Err(error) => errors.push(format!("{label} · {error}")),
                }
            }
            if !errors.is_empty() {
                return Err(format!("No files imported. {}", errors.join(" · ")));
            }
        }
        if let Job::DeleteMedia(_, index) = &job {
            if *index >= active.items.len() { return Err("Media selection changed.".into()); }
            if active.project.is_none() && (active.file.is_some() || active.items[*index].unavailable.is_some()) {
                // Legacy lists have no journal and may contain missing files.
                Arc::make_mut(&mut active.items).remove(*index);
                active.selected = None;
                active.dirty = true;
                return Ok(Change::Edited(active, "Removed from the media list."));
            }
        }
        let job = match job {
            Job::Import(_, _) if active.project.is_some() || active.file.is_none() => {
                let asset = verified_source(&path, None)?;
                if !inventory && active.project.is_none() && active.items.is_empty()
                    && active.splices.is_none()
                    && asset.width > 0
                    && !matches!(asset.format.as_str(), "WEBP-ANIM" | "WEBM")
                    && !creator_probe::is_still(&asset.format)
                {
                    imported_first = Some(asset);
                    job
                } else {
                    additions.push(asset);
                    Job::Splices(active.clone(), Vec::new(), None, Vec::new())
                }
            }
            other => other,
        };
        let new_take = (take || matches!(job, Job::SceneRevision(..) | Job::DeleteMedia(..) | Job::Splices(..))) && active.project.is_none();
        if matches!(job, Job::Snapshot(..)) || new_take {
            if active.project.is_none() {
                // An unnamed project can have independent historical versions
                // with Auto-save disabled. Initialize only its private store;
                // never publish or overwrite a public working packet here.
                let verified = active.items.iter()
                    .map(|asset| verified_source(&asset.path, Some(asset)))
                    .collect::<Result<Vec<_>, _>>()?;
                let media = verified.iter().map(source).collect::<Result<Vec<_>, _>>()?;
                let directory = workspace()?;
                let store = directory.path().join("project.ccp");
                let seed = RandomState::new();
                let id = (u128::from(seed.hash_one((&store, 0_u8))) << 64)
                    | u128::from(seed.hash_one((&store, 1_u8)));
                let project = ProjectSnapshot {
                    project_id: id.to_string(), revision: Revision(0),
                    settings: ProjectSettings {
                        intent: ProjectIntent {
                            stream_info: verified.iter().filter_map(|a| {
                                Some((a.source_id?, a.streams.clone()))
                            }).collect(),
                            ..Default::default()
                        },
                        timeline_rate: Rate { numerator: NonZeroU32::new(60).unwrap(), denominator: NonZeroU32::MIN },
                        audio_rate: NonZeroU32::new(48_000).unwrap(), layouts: Vec::new(),
                    },
                    media, clips: Vec::new(), attachments: Vec::new(), maps: Vec::new(),
                    graphics: Vec::new(), audio: Vec::new(), dependencies: Vec::new(), dependency_versions: Vec::new(),
                };
                let update = save_transactional_snapshot(ctx, ProjectCommand::Create(&project), &store)
                    .map_err(|_| "Cannot initialize the unnamed project for version history.")?;
                if update.maintenance_pending {
                    return Err("The initial project backup is incomplete. Check free space and retry.".into());
                }
                active.approved = Arc::new(project.media.iter().map(|media| (
                    media.original.path.clone(), (media.original.sha256, media.original.bytes),
                )).collect());
                active.items = Arc::new(verified);
                active.file = Some(store);
                active.project = Some((id, 0));
                active.workspace = Some(directory);
            }
            if let Job::Snapshot(_, operation) = &job {
                return history::snapshot(ctx, active, operation).map(Change::History);
            }
        }
        // CC-32.01–05 / CC-36.01–06 / CC-50.03–06. Save a self-contained
        // current-revision packet. The working store retains its full undo
        // history; reopening a portable packet starts from its saved revision.
        if matches!(job, Job::Save(_) | Job::SaveAs(_) | Job::AutoSave(_) | Job::New) {
            if path.extension().is_none() { path.set_extension("ccpro"); }
            if !path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ccpro")) {
                return Err("Use a .ccpro filename for the project packet.".into());
            }
            let parent = path.parent().filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new(".")).canonicalize()
                .map_err(|_| "Cannot access the project destination.")?;
            path = parent.join(path.file_name().ok_or("Choose a project filename.")?);
            let parent_before = parent.symlink_metadata()
                .map_err(|_| "Cannot inspect the project directory.")?;
            if !parent_before.is_dir() {
                return Err("Choose an existing project directory.".into());
            }
            let expected = if active.document.as_ref() == Some(&path) {
                Some(active.packet_identity.ok_or("Reopen this packet before replacing it.")?)
            } else { None };

            // Cooperate with other app processes, reject redirected locks,
            // and never replace an unrelated file picked for Save As.
            let mut lock_name = path.as_os_str().to_owned();
            lock_name.push(".writer");
            let lock_path = Path::new(&lock_name);
            let exists = match lock_path.symlink_metadata() {
                Ok(metadata) if metadata.is_file() && metadata.len() == 0 => true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
                _ => return Err("The destination writer lock is invalid. Choose another name.".into()),
            };
            let mut options = std::fs::OpenOptions::new();
            options.read(true).write(true).create_new(!exists);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NOFOLLOW);
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::OpenOptionsExt;
                options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
            }
            // CC-06. Check the volume actually selected by the picker.
            // Do not start a packet transaction on a full or read-only drive.
            use creator_platform::cc_006::{evaluate_local_access, LocalRequirement};
            use creator_contracts::domain::AccessDecision;
            let writer = fs4::available_space(&parent).and_then(|space| {
                options.open(lock_path).map(|file| (file, space))
            });
            let (writer, available) = match writer {
                Ok((file, space)) => (Some(file), Ok(space)),
                Err(error) => (None, Err(error)),
            };
            match evaluate_local_access(ctx, "Saving the project", LocalRequirement::Storage {
                available, required: 1,
            }).map_err(|_| "Save cancelled.")? {
                AccessDecision::Available => {}
                AccessDecision::NeedsPermission(reason) | AccessDecision::Deferred(reason)
                | AccessDecision::NeedsDevice(reason) | AccessDecision::Unavailable(reason) => return Err(reason),
            }
            let writer = writer.ok_or("Cannot reserve this destination. Choose another name or retry.")?;
            writer.try_lock().map_err(|_| "Another process is saving this project. Retry later.")?;
            let locked = writer.metadata().map_err(|_| "Cannot verify the destination lock.")?;
            let named = lock_path.symlink_metadata().map_err(|_| "Cannot verify the destination lock.")?;
            if !locked.is_file() || !named.is_file() || locked.len() != 0 || named.len() != 0 {
                return Err("The destination writer lock changed. Nothing was overwritten.".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if locked.nlink() != 1 || named.nlink() != 1
                    || locked.dev() != named.dev() || locked.ino() != named.ino()
                {
                    return Err("The destination writer lock changed. Nothing was overwritten.".into());
                }
            }
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if (locked.file_attributes() | named.file_attributes()) & 0x400 != 0 {
                    return Err("Choose a destination without redirected writer files.".into());
                }
            }
            let verify_target = |verify_content: bool| -> Result<Option<std::fs::Metadata>, String> {
                let now = parent.symlink_metadata().map_err(|_| "The project directory disappeared.")?;
                if !now.is_dir() || parent.canonicalize().ok().as_ref() != Some(&parent) {
                    return Err("The project directory changed. Nothing was overwritten.".into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if now.dev() != parent_before.dev() || now.ino() != parent_before.ino() {
                        return Err("The project directory changed. Nothing was overwritten.".into());
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if now.file_attributes() & 0x400 != 0
                        || now.creation_time() != parent_before.creation_time()
                    {
                        return Err("The project directory changed. Nothing was overwritten.".into());
                    }
                }
                for suffix in ["-wal", "-shm", "-journal"] {
                    let mut name = path.as_os_str().to_owned();
                    name.push(suffix);
                    match std::fs::symlink_metadata(Path::new(&name)) {
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
                        _ => return Err("The destination is in use as a live database. Choose a new name.".into()),
                    }
                }
                match (path.symlink_metadata(), expected) {
                    (Err(error), None) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
                    (Ok(metadata), Some(identity)) if metadata.is_file() => {
                        if metadata.len() != identity.1 {
                            return Err("This packet changed on disk. Reopen it or use Save As. Nothing was overwritten.".into());
                        }
                        // CC-36.03 / .05. The writer lease and original file
                        // identity span staging. Verify the expected content
                        // once at the final publication boundary, then compare
                        // the initial metadata below; no public bytes are
                        // replaced before both guards pass.
                        if verify_content {
                            let record = hash_file(&path)?;
                            if (record.sha256, record.bytes) != identity {
                                return Err("This packet changed on disk. Reopen it or use Save As. Nothing was overwritten.".into());
                            }
                        }
                        Ok(Some(metadata))
                    }
                    _ => Err("The destination exists or the open packet was moved. Choose an unused .ccpro name.".into()),
                }
            };
            let target_before = verify_target(false)?;
            let mut maintenance_pending = false;
            let project = if let (Some(store), Some((project_id, revision))) = (&active.file, active.project) {
                let command = if matches!(job, Job::AutoSave(_)) && !active.maintenance_pending {
                    ProjectCommand::ReadRevision
                } else { ProjectCommand::Open };
                let current = save_transactional_snapshot(ctx, command, store)
                    .map_err(|_| "The project changed or is unavailable. Reopen it before saving.")?;
                if current.project.project_id != project_id.to_string()
                    || current.project.revision.0 != revision
                {
                    return Err("The project changed before saving. The active project was kept.".into());
                }
                maintenance_pending |= current.maintenance_pending;
                current.project
            } else {
                // Legacy lists grant no reads. Every source must already
                // have been explicitly imported before conversion to a packet.
                let verified = active.items.iter()
                    .map(|asset| verified_source(&asset.path, Some(asset)))
                    .collect::<Result<Vec<_>, _>>()?;
                let media = verified.iter().map(source).collect::<Result<Vec<_>, _>>()?;
                active.approved = Arc::new(media.iter().map(|media| (
                    media.original.path.clone(), (media.original.sha256, media.original.bytes)
                )).collect());
                active.items = Arc::new(verified);
                let seed = RandomState::new();
                let project_id = ((u128::from(seed.hash_one((&path, 0_u8))) << 64)
                    | u128::from(seed.hash_one((&path, 1_u8)))).to_string();
                ProjectSnapshot {
                    project_id, revision: Revision(0),
                    settings: ProjectSettings {
                        intent: ProjectIntent {
                            stream_info: active.items.iter().filter_map(|a| {
                                Some((a.source_id?, a.streams.clone()))
                            }).collect(),
                            ..Default::default()
                        },
                        timeline_rate: Rate { numerator: NonZeroU32::new(60).unwrap(), denominator: NonZeroU32::MIN },
                        audio_rate: NonZeroU32::new(48_000).unwrap(), layouts: Vec::new(),
                    },
                    media, clips: Vec::new(), attachments: Vec::new(), maps: Vec::new(),
                    graphics: Vec::new(), audio: Vec::new(), dependencies: Vec::new(),
                    dependency_versions: Vec::new(),
                }
            };
            let project_id = project.project_id.parse::<u128>()
                .map_err(|_| "Unsupported project identity.")?;
            if project_id.to_string() != project.project_id {
                return Err("Unsupported project identity.".into());
            }
            for file in project.media.iter().map(|media| &media.original)
                .chain(project.dependencies.iter().map(|dependency| &dependency.file))
            {
                if active.approved.get(&file.path) != Some(&(file.sha256, file.bytes)) {
                    return Err("A project source has not been authorized. Import or locate the original before saving a self-contained packet.".into());
                }
                if file.path == path {
                    return Err("Choose a project filename separate from every source file.".into());
                }
            }

            // Detach a legacy writable store when adopting the packet format.
            // SQLite's backup preserves the full live history and job tables;
            // subsequent edits must not mutate the original legacy document.
            if active.workspace.is_none() {
                let workspace = workspace()?;
                let store = workspace.path().join("project.ccp");
                let update = if active.project.is_some() {
                    use rusqlite::{Connection, OpenFlags, backup::{Backup, StepResult}};
                    let flags = OpenFlags::SQLITE_OPEN_NOFOLLOW | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE;
                    let read = Connection::open_with_flags(active.file.as_ref().ok_or("The live project is unavailable.")?, flags | OpenFlags::SQLITE_OPEN_READ_ONLY)
                        .map_err(|_| "Cannot read the source project.")?;
                    read.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON; BEGIN DEFERRED;")
                        .map_err(|_| "Cannot pin the source project revision.")?;
                    let identity: (String, String) = read.query_row(
                        "SELECT project_id,head FROM projects WHERE singleton=1", [],
                        |row| Ok((row.get(0)?, row.get(1)?)))
                        .map_err(|_| "Cannot read the source project identity.")?;
                    if identity != (project.project_id.clone(), project.revision.0.to_string()) {
                        return Err("The project changed during saving. The active project was kept.".into());
                    }
                    let mut output = Connection::open_with_flags(&store, flags | OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE)
                        .map_err(|_| "Cannot stage the live project database.")?;
                    {
                        let backup = Backup::new(&read, &mut output)
                            .map_err(|_| "Cannot start the project backup.")?;
                        loop {
                            check()?;
                            match backup.step(128).map_err(|_| "Could not copy the project. Check free space.")? {
                                StepResult::Done => break,
                                StepResult::More => (),
                                _ => return Err("The project backup is busy. Retry saving.".into()),
                            }
                        }
                    }
                    read.close().map_err(|_| "Could not release the project snapshot.")?;
                    output.close().map_err(|_| "Could not finish the project backup.")?;
                    save_transactional_snapshot(ctx, ProjectCommand::Open, &store)
                } else {
                    save_transactional_snapshot(ctx, ProjectCommand::Create(&project), &store)
                }.map_err(|_| "Could not prepare the local project store. The active project was kept.")?;
                if update.maintenance_pending {
                    return Err("The working project backup is incomplete. Check free space and retry.".into());
                }
                active.file = Some(store);
                active.workspace = Some(workspace);
            }

            let mut staging = tempfile::Builder::new();
            staging.prefix(".ccpro-save-");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                staging.permissions(std::fs::Permissions::from_mode(0o700));
            }
            let private = staging.tempdir_in(&parent)
                .map_err(|_| "Cannot stage a project packet in this directory.")?;
            let staged = private.path().join("project.ccpro");
            let selected = project.media.iter().map(|media| media.id).collect::<Vec<_>>();
            let packed = creator_storage::cc_036::consolidate_portable_project(
                ctx, PortableCommand::Create { snapshot: &project, selected: &selected }, &staged,
            ).map_err(|failure| match failure {
                Failure::Cancelled(_) => "Project save cancelled. The previous packet was kept.",
                Failure::Invalid(_) => "A source changed or a dependency is invalid. Nothing was overwritten.",
                _ => "Could not create the project packet. Check sources, permissions and free space.",
            })?;
            let record = match packed {
                PortableResult::NeedsDependencies(issues) => return Ok(Change::DependencyIssues(Arc::new(issues))),
                PortableResult::Ready { file, maintenance_pending: pending, .. } => {
                    maintenance_pending |= pending;
                    file
                }
            };
            // Auto Save packs the immutable, verified revision read above.
            // A newer local edit is journaled independently and stays dirty.
            // Manual publication still requires the exact live head.
            if !matches!(job, Job::AutoSave(_)) {
                let current = save_transactional_snapshot(ctx, ProjectCommand::Open,
                    active.file.as_ref().ok_or("The working project is unavailable.")?)
                    .map_err(|_| "The project changed while saving. The previous packet was kept.")?;
                if current.project.project_id != project.project_id || current.project.revision != project.revision {
                    return Err("The project changed while saving. The previous packet was kept.".into());
                }
                maintenance_pending |= current.maintenance_pending;
            }
            let target_after = verify_target(true)?;
            if let (Some(before), Some(after)) = (&target_before, &target_after) {
                if before.modified().ok() != after.modified().ok() || before.len() != after.len() {
                    return Err("The packet changed while saving. Nothing was overwritten.".into());
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if before.dev() != after.dev() || before.ino() != after.ino()
                        || before.ctime() != after.ctime() || before.ctime_nsec() != after.ctime_nsec()
                    {
                        return Err("The packet changed while saving. Nothing was overwritten.".into());
                    }
                }
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if before.creation_time() != after.creation_time() {
                        return Err("The packet changed while saving. Nothing was overwritten.".into());
                    }
                }
            }
            check()?;
            let staged = tempfile::TempPath::try_from_path(&record.path)
                .map_err(|_| "Cannot publish the staged project packet.")?;
            if expected.is_some() {
                staged.persist(&path).map_err(|_| "Cannot replace the project packet. The previous file was kept.")?;
            } else {
                staged.persist_noclobber(&path).map_err(|_| "Cannot publish this project packet. Choose an unused filename.")?;
            }
            // Publication is the commit point. A late cancellation or a
            // directory-sync failure cannot hide the successfully saved file.
            #[cfg(unix)]
            if std::fs::File::open(&parent).and_then(|folder| folder.sync_all()).is_err() {
                maintenance_pending = true;
            }
            // The old record never authorizes recovery over a newer packet:
            // its digest must match the explicitly opened public file. A
            // crash between packet publication and this record falls back to
            // that complete packet. Save retry repairs a failed record write.
            let recovery = Recovery {
                schema: 1, document: path.clone(), sha256: record.sha256,
                bytes: record.bytes, project: project.project_id.clone(),
                restored_revision: None, active_version: active.active_version,
            };
            maintenance_pending |= active.workspace.as_ref()
                .is_none_or(|workspace| bind_workspace(workspace, &recovery).is_err());
            // Atomic replacement creates a new file identity. Refresh the
            // bookmark after commit, without misreporting a completed save.
            if active.grants.authorize(&path, Kind::Document, true).is_err() {
                maintenance_pending = true;
                active.job_notice = Some("Saved. Use Open to renew access to this project.");
            }
            active.document = Some(path);
            active.packet_identity = Some((record.sha256, record.bytes));
            active.history_access = None;
            active.project = Some((project_id, project.revision.0));
            active.maintenance_pending = maintenance_pending;
            active.dirty = false;
            if let Some(directory) = draft_directory {
                let _ = directory.keep();
            }
            let source_ids = project.media.iter().map(|media| (
                (media.original.path.as_path(), media.original.sha256, media.original.bytes), media.id.0,
            )).collect::<std::collections::BTreeMap<_, _>>();
            for asset in Arc::make_mut(&mut active.items) {
                if asset.source_id.is_none() {
                    if let Some((sha256, bytes)) = asset.identity {
                        asset.source_id = source_ids.get(&(asset.path.as_path(), sha256, bytes)).copied();
                    }
                }
            }
            return Ok(if matches!(job, Job::New) { Change::Reopened(active) } else { Change::Saved(active) });
        }

        let packet_open = matches!(job, Job::Open)
            && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ccpro"));
        let packet_workspace = if packet_open {
            Some(workspace()?)
        } else { None };
        let portable_destination = packet_workspace.as_ref()
            .map(|workspace| workspace.path().join("project.ccp")).or(portable_destination);
        let mut portable_update = None;
        let mut recovered_changes = false;
        let mut historical_access = None;
        // CC-31.01–06. Never attach a legacy file to the writer or the recent
        // project list. The new workspace survives only a successful handoff.
        if matches!(job, Job::Open | Job::ResolvePortable(_)) && !restoring
            && path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
        {
            let original = hash_file(&path)?;
            if let Job::ResolvePortable(review) = &job
                && (original.sha256, original.bytes) != (review.bundle.1, review.bundle.2)
            {
                return Err("The original changed. Cancel and reopen it to review the new version.".into());
            }
            let directory = workspace()?;
            let store = directory.path().join("project.ccp");
            let handle = tokio::runtime::Handle::current();
            let result = creator_storage::cc_031::migrate_legacy_copy(
                ctx, &original, &store,
                match &job {
                    Job::ResolvePortable(review) if review.destination.is_none() => Some(review.bundle.1),
                    _ => None,
                },
                |label| {
                    // The path in the document must never become a read grant.
                    let name: String = label.rsplit(['/', '\\']).next().unwrap_or("")
                        .chars().filter(|c| !c.is_control()).take(120).collect();
                    let selected = handle.block_on(migration_dialog.clone()
                        .set_title(format!("Select the original for {name}"))
                        .pick_file()).ok_or(Failure::Cancelled("CC-31"))?;
                    #[cfg(target_os = "macos")]
                    let _selected = creator_resources::file_access::picked(selected.path(), false);
                    active.grants.authorize(selected.path(), Kind::Media, true)
                        .map_err(|_|Failure::Unavailable("Select the original again."))?;
                    let asset = verified_source(selected.path(), None)
                        .map_err(|_|Failure::Unavailable("Cannot verify the selected original. Check the file and retry."))?;
                    let media = source(&asset).map_err(|_|Failure::Invalid("Invalid original media."))?;
                    Ok((media,asset.streams))
                },
            );
            use creator_storage::cc_031::Migration;
            let update = match result {
                Ok(Migration::Review(issues)) => {
                    return Ok(Change::PortableNeeds(Arc::new(PortableReview {
                        grants: active.grants,
                        bundle: (original.path, original.sha256, original.bytes),
                        destination: None, originals: Vec::new(), issues,
                    })));
                }
                Ok(Migration::Created(update)) => *update,
                Err(Failure::Cancelled(_)) => return Ok(Change::Cancelled),
                Err(Failure::Invalid("CC-31" | "CC-30" | "CC-32")) =>
                    return Err("Check the version 1 project and the duration of its selected originals.".into()),
                Err(Failure::Unavailable("CC-31" | "CC-32")) =>
                    return Err("Cannot create the project copy. Check free space and permissions.".into()),
                Err(Failure::Invalid(reason) | Failure::Unavailable(reason)) => return Err(reason.into()),
                Err(_) => return Err("Cannot migrate this project. The original has been kept.".into()),
            };
            check()?;
            active.approved = Arc::new(update.project.media.iter().map(|m|
                (m.original.path.clone(),(m.original.sha256,m.original.bytes))).collect());
            active.workspace = Some(directory);
            active.job_notice = Some("Version 1 copy opened. Use Save As to keep the new project.");
            recovered_changes = true;
            path = store;
            portable_update = Some(update);
        }
        if let Some(mut destination) = portable_destination {
            if destination.extension().is_none() {
                destination.set_extension("ccp");
            }
            if !destination.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccp")) {
                return Err("Choose an unused .ccp name for the restored project.".into());
            }
            if packet_open {
                // Retain the caller's explicit document grant under a stable
                // canonical parent, without resolving a symlink at the file.
                let parent = path.parent().filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or(Path::new(".")).canonicalize()
                    .map_err(|_| "Cannot access the project packet directory.")?;
                path = parent.join(path.file_name().ok_or("Choose a project packet filename.")?);
                historical_access = history::access(&path)?;
            }
            let known = if let Job::ResolvePortable(review) = &job {
                Some(FileRecord { path: review.bundle.0.clone(), sha256: review.bundle.1, bytes: review.bundle.2 })
            } else if packet_open && historical_access.is_none() && !restoring {
                // CC-36 / CC-50. Open and Open Recent need only one pass over
                // the selected packet. Storage hashes as it stages the data.
                None
            } else {
                Some(hash_file(&path)?)
            };
            if let Some(bundle) = &known && historical_access.as_ref().is_some_and(|(version, _)|
                version.packet_identity != (bundle.sha256, bundle.bytes))
            {
                return Err("The historical packet changed or is corrupt. Your active project was kept.".into());
            }
            let mut originals = if let Job::ResolvePortable(review) = &job {
                review.originals.iter().map(|(path, sha256, bytes)| FileRecord {
                    path: path.clone(), sha256: *sha256, bytes: *bytes
                }).collect::<Vec<_>>()
            } else {
                Vec::new()
            };
            let mut chosen = Vec::with_capacity(supplied_originals.len());
            for original in supplied_originals {
                check()?;
                chosen.push(hash_file(&original)?);
            }
            // CC-36.06. A new explicit selection resolves an earlier
            // ambiguous identity. Preserve duplicates within this new batch
            // so storage can still require the user to choose one location.
            originals.retain(|old| !chosen.iter().any(|new| new.path == old.path
                || (new.bytes == old.bytes && new.sha256 == old.sha256)));
            originals.extend(chosen);
            let mut staged = None;
            let command = if let Some(bundle) = &known {
                PortableCommand::Open { bundle, originals: &originals }
            } else {
                PortableCommand::OpenDocument {
                    path: &path,
                    identity: &mut staged,
                    threads: creator_resources::Hardware::detect()
                        .budget(&creator_resources::Settings::load().unwrap_or_default()).threads,
                }
            };
            let result = creator_storage::cc_036::consolidate_portable_project(ctx, command, &destination)
            .map_err(|failure| match failure {
                Failure::Cancelled(_) => "Portable open cancelled.",
                Failure::Invalid(_) => "This bundle is corrupt, unsafe, or the destination is already in use. The active project was kept.",
                _ => "Could not reopen the portable project. Check the selected files, destination and free space.",
            })?;
            let bundle = known.or(staged).ok_or("Could not verify the opened project.")?;
            match result {
                PortableResult::NeedsDependencies(issues) => {
                    // A .ccpro save includes every source. An incomplete
                    // packet cannot become the active self-contained project.
                    if packet_open {
                        return Ok(Change::DependencyIssues(Arc::new(issues)));
                    }
                    return Ok(Change::PortableNeeds(Arc::new(PortableReview {
                        grants: active.grants,
                        bundle: (bundle.path, bundle.sha256, bundle.bytes),
                        destination: Some(destination),
                        originals: originals.into_iter().map(|file| (file.path, file.sha256, file.bytes)).collect(),
                        issues,
                    })));
                }
                PortableResult::Ready { file, project: Some(mut update), maintenance_pending } => {
                    path = file.path;
                    // These files were just verified and materialized under
                    // the explicit portable-open grant, not read from a path list.
                    active.approved = Arc::new(update.project.media.iter().map(|source| &source.original)
                        .chain(update.project.dependencies.iter().map(|dependency| &dependency.file))
                        .map(|file| (file.path.clone(), (file.sha256, file.bytes))).collect());
                    if packet_open {
                        let fresh = packet_workspace.as_ref().ok_or("The project workspace is unavailable.")?;
                        let root = fresh.path().parent().ok_or("Invalid project workspace location.")?;
                        #[cfg(unix)]
                        let owner = fresh.path().symlink_metadata()
                            .map_err(|_| "Cannot inspect the private project workspace.")?;
                        let entries = std::fs::read_dir(root)
                            .map_err(|_| "Cannot inspect project recovery data. The active project was kept.")?;
                        let mut recovered = None;
                        for entry in entries.filter(|_| !restoring && historical_access.is_none()) {
                            check()?;
                            let entry = entry.map_err(|_| "Cannot inspect project recovery data.")?;
                            if !entry.file_name().to_string_lossy().starts_with("ccpro-workspace-")
                                || entry.path() == fresh.path()
                            { continue; }
                            let directory = entry.path();
                            let Ok(metadata) = directory.symlink_metadata() else { continue };
                            if !metadata.is_dir() { continue; }
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::MetadataExt;
                                if metadata.uid() != owner.uid() || metadata.mode() & 0o077 != 0 {
                                    continue;
                                }
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::MetadataExt;
                                if metadata.file_attributes() & 0x400 != 0 { continue; }
                            }
                            // A fixed-name lease in an owned directory is the
                            // authority to recover; manifest paths grant nothing.
                            let lease_path = directory.join("workspace.lock");
                            let Ok(named) = lease_path.symlink_metadata() else { continue };
                            if !named.is_file() || named.len() != 0 { continue; }
                            let mut options = std::fs::OpenOptions::new();
                            options.read(true).write(true);
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::OpenOptionsExt;
                                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::OpenOptionsExt;
                                options.custom_flags(0x0020_0000);
                            }
                            let Ok(lease) = options.open(&lease_path) else { continue };
                            if lease.try_lock().is_err() { continue; }
                            let Ok(locked) = lease.metadata() else { continue };
                            if !locked.is_file() || locked.len() != 0 { continue; }
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::MetadataExt;
                                if named.uid() != owner.uid() || locked.uid() != owner.uid()
                                    || named.nlink() != 1 || locked.nlink() != 1
                                    || named.dev() != locked.dev() || named.ino() != locked.ino()
                                { continue; }
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::MetadataExt;
                                if (named.file_attributes() | locked.file_attributes()) & 0x400 != 0
                                    || named.creation_time() != locked.creation_time()
                                { continue; }
                            }
                            let manifest_path = directory.join("recovery.json");
                            let Ok(manifest_metadata) = manifest_path.symlink_metadata() else { continue };
                            if !manifest_metadata.is_file() || manifest_metadata.len() > 65_536 { continue; }
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::MetadataExt;
                                if manifest_metadata.uid() != owner.uid() || manifest_metadata.nlink() != 1 { continue; }
                            }
                            options.write(false);
                            let Ok(manifest) = options.open(&manifest_path) else { continue };
                            let Ok(observed) = manifest.metadata() else { continue };
                            if !observed.is_file() || observed.len() != manifest_metadata.len()
                                || observed.modified().ok() != manifest_metadata.modified().ok()
                            { continue; }
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::MetadataExt;
                                if observed.uid() != owner.uid() || observed.nlink() != 1
                                    || observed.ino() != manifest_metadata.ino()
                                    || observed.dev() != manifest_metadata.dev()
                                { continue; }
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::MetadataExt;
                                if (observed.file_attributes() | manifest_metadata.file_attributes()) & 0x400 != 0
                                    || observed.creation_time() != manifest_metadata.creation_time()
                                { continue; }
                            }
                            let mut bytes = Vec::new();
                            if manifest.take(65_537).read_to_end(&mut bytes).is_err() || bytes.len() > 65_536 { continue; }
                            let Ok(binding) = serde_json::from_slice::<Recovery>(&bytes) else { continue };
                            if binding.schema != 1 || binding.document != bundle.path
                                || binding.sha256 != bundle.sha256 || binding.bytes != bundle.bytes
                                || binding.project != update.project.project_id
                            { continue; }
                            let failure = format!("Recovery data for this project could not be verified. Your active project and recovery files were kept at {}.", directory.display());
                            let store = directory.join("project.ccp");
                            let store_metadata = store.symlink_metadata().map_err(|_| failure.clone())?;
                            if !store_metadata.is_file() { return Err(failure); }
                            #[cfg(unix)]
                            {
                                use std::os::unix::fs::MetadataExt;
                                if store_metadata.uid() != owner.uid() || store_metadata.nlink() != 1 {
                                    return Err(failure);
                                }
                            }
                            #[cfg(windows)]
                            {
                                use std::os::windows::fs::MetadataExt;
                                if store_metadata.file_attributes() & 0x400 != 0 { return Err(failure); }
                            }
                            // Open retains the caller's cancellation token;
                            // the verified binding and head below fence identity.
                            let candidate = save_transactional_snapshot(ctx, ProjectCommand::Open, &store)
                                .map_err(|_| failure.clone())?;
                            if candidate.project.project_id != update.project.project_id
                                || candidate.project.revision.0 < binding.restored_revision.unwrap_or(update.project.revision.0)
                            { return Err(failure); }
                            if candidate.project.revision == update.project.revision && binding.restored_revision.is_none() {
                                // No committed edits are newer than this exact
                                // saved packet. Prefer its embedded originals,
                                // even if the old external originals moved.
                                // CC-36 packets intentionally begin new history.
                                drop(Workspace {
                                    directory, _lease: lease,
                                    cleanup: std::sync::atomic::AtomicBool::new(true),
                                });
                                continue;
                            }
                            if recovered.is_some() {
                                return Err(format!("Multiple recovery copies match this project. Resolve the duplicate recovery folders in {} before reopening. Your active project and every recovery copy were kept.", root.display()));
                            }
                            // Retain the lease without cleanup ownership until
                            // every candidate and recovered file has been checked.
                            recovered = Some((directory, lease, candidate, binding));
                        }
                        if let Some((directory, lease, candidate, binding)) = recovered {
                            let mut approved = std::collections::BTreeMap::new();
                            for file in candidate.project.media.iter().map(|media| &media.original)
                                .chain(candidate.project.dependencies.iter().map(|dependency| &dependency.file))
                            {
                                check()?;
                                let Ok(relative) = file.path.strip_prefix(&directory) else { continue };
                                let mut components = relative.components();
                                let Some(std::path::Component::Normal(assets)) = components.next() else { continue };
                                if !assets.to_string_lossy().starts_with("ccp-assets-") { continue; }
                                let Some(std::path::Component::Normal(kind)) = components.next() else { continue };
                                if kind != "media" && kind != "dependencies" { continue; }
                                if !components.all(|part| matches!(part, std::path::Component::Normal(_))) { continue; }
                                #[cfg(unix)]
                                {
                                    use std::os::unix::fs::MetadataExt;
                                    let Ok(metadata) = file.path.symlink_metadata() else { continue };
                                    if !metadata.is_file() || metadata.uid() != owner.uid() || metadata.nlink() != 1 { continue; }
                                }
                                let mut safe = true;
                                let mut folder = file.path.parent();
                                while let Some(parent) = folder {
                                    if parent == directory { break; }
                                    if !parent.starts_with(&directory) { safe = false; break; }
                                    let Ok(metadata) = parent.symlink_metadata() else { safe = false; break };
                                    if !metadata.is_dir() { safe = false; break; }
                                    #[cfg(windows)]
                                    {
                                        use std::os::windows::fs::MetadataExt;
                                        if metadata.file_attributes() & 0x400 != 0 { safe = false; break; }
                                    }
                                    folder = parent.parent();
                                }
                                if safe {
                                    if let Ok(verified) = hash_file(&file.path) {
                                        if verified.sha256 == file.sha256 && verified.bytes == file.bytes {
                                            approved.insert(file.path.clone(), (file.sha256, file.bytes));
                                        }
                                    }
                                    check()?;
                                }
                            }
                            recovered_changes = binding.restored_revision.is_some()
                                || candidate.project.revision != update.project.revision;
                            path = directory.join("project.ccp");
                            update = candidate;
                            active.approved = Arc::new(approved);
                            active.active_version = binding.active_version;
                            active.workspace = Some(Arc::new(Workspace {
                                directory, _lease: lease,
                                cleanup: std::sync::atomic::AtomicBool::new(false),
                            }));
                            active.job_notice = Some(if recovered_changes {
                                "Recovered committed edits after an interrupted session. Save the packet; reauthorize any external originals before use."
                            } else {
                                "Recovered the project workspace. Reauthorize any external originals before use."
                            });
                        } else {
                            active.workspace = packet_workspace;
                        }
                        let binding = Recovery {
                            schema: 1, document: bundle.path.clone(), sha256: bundle.sha256,
                            bytes: bundle.bytes, project: update.project.project_id.clone(),
                            restored_revision: recovered_changes.then_some(update.project.revision.0),
                            active_version: active.active_version,
                        };
                        if active.workspace.as_ref().is_none_or(|workspace| bind_workspace(workspace, &binding).is_err()) {
                            update.maintenance_pending = true;
                            active.job_notice = Some("Project opened, but its recovery record needs a Save retry.");
                        }
                        active.document = Some(bundle.path);
                        active.packet_identity = Some((bundle.sha256, bundle.bytes));
                        if let Some((version, lease)) = &historical_access {
                            // Internal history packets are immutable inputs.
                            // Explicit Open makes a detached working copy;
                            // background Save assigns its own project path.
                            active.document = None;
                            active.packet_identity = None;
                            active.active_version = Some(version.sequence);
                            active.history_access = Some(lease.clone());
                        }
                    }
                    update.maintenance_pending |= maintenance_pending;
                    portable_update = Some(update);
                }
                PortableResult::Ready { project: None, .. } => return Err("Portable project was not reopened.".into()),
            }
        }
        // CC-35.02, .04–06. Preview and commit are distinct commands. Both
        // bind to the same durable revision and perform every read off the UI.
        let mut relinked = Vec::new();
        if matches!(job, Job::Locate(..) | Job::RelinkFolder(_) | Job::ApplyRelink(..) | Job::Consolidate(..)) {
            let store = active.file.as_ref().ok_or("Save a named project before relinking or consolidating.")?;
            let project_key = active.project.ok_or("Use a .ccp project for relinking and portable snapshots.")?;
            let current = save_transactional_snapshot(ctx, ProjectCommand::Open, store)
                .map_err(|_| "The project changed or is unavailable. Reopen it before continuing.")?;
            let project = current.project;
            if matches!(job, Job::Consolidate(..)) {
                if path.extension().is_none() {
                    path.set_extension("ccpbundle");
                }
                if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccpbundle")) {
                    return Err("Use a .ccpbundle filename for a portable project.".into());
                }
                let Job::Consolidate(_, ids) = &job else {
                    return Err("No portable selection was supplied.".into());
                };
                let selected = ids.iter().copied().map(SourceId).collect::<Vec<_>>();
                return match creator_storage::cc_036::consolidate_portable_project(
                    ctx, PortableCommand::Create { snapshot: &project, selected: &selected }, &path,
                ) {
                    Ok(PortableResult::Ready { file, maintenance_pending, .. }) => Ok(Change::PortableCreated(file.path, maintenance_pending)),
                    Ok(PortableResult::NeedsDependencies(issues)) => Ok(Change::DependencyIssues(Arc::new(issues))),
                    Err(Failure::Cancelled(_)) => Ok(Change::Cancelled),
                    Err(Failure::Invalid(_)) => Err("A source changed, a dependency is invalid, or the destination exists. Nothing was overwritten.".into()),
                    Err(_) => Err("Could not create the portable project. Check originals, permissions and free space.".into()),
                };
            }
            if let Job::ApplyRelink(_, preview) = &job {
                if project_key != preview.project {
                    return Err("The project changed since this preview. Search again before applying.".into());
                }
                for item in &preview.sources {
                    let Some(index) = item.selected else { continue };
                    check()?;
                    let candidate = item.candidates.get(index).ok_or("Invalid relink selection.")?;
                    let original = project.media.iter().find(|media| media.id.0 == item.id)
                        .ok_or("The source is no longer in the project.")?;
                    if original.original.path != item.original {
                        return Err("The original reference changed. Search again before applying.".into());
                    }
                    let candidate = RelinkCandidate {
                        original_id: original.id,
                        file: FileRecord { path: candidate.path.clone(), sha256: candidate.sha256, bytes: candidate.bytes },
                        metadata: candidate.metadata.as_ref().map(|(format, duration_ms, width, height)| MediaMetadata {
                            format: format.clone(), duration_ms: *duration_ms, width: *width, height: *height,
                        }),
                        sampled_sha256: candidate.sampled_sha256,
                        verified: candidate.verified,
                    };
                    let report = creator_storage::cc_035::relink_by_digest(ctx, original, RelinkAction::Verify(&candidate))
                        .map_err(|error| match error {
                            Failure::Cancelled(_) => "Relink cancelled.",
                            _ => "A selected original changed or became inaccessible. Search again; no edit was committed.",
                        })?;
                    let replacement = report.replacement.ok_or_else(|| {
                        if report.notices.is_empty() {
                            "A selected original could not be verified. No edit was committed.".to_owned()
                        } else {
                            report.notices.join("\n")
                        }
                    })?;
                    Arc::make_mut(&mut active.approved).insert(
                        replacement.original.path.clone(),
                        (replacement.original.sha256, replacement.original.bytes),
                    );
                    relinked.push(replacement);
                }
                if relinked.is_empty() {
                    return Err("Choose at least one verified candidate before applying.".into());
                }
                path = store.clone();
            } else {
                let selected = if let Job::Locate(_, index) = &job {
                    Some(active.items.get(*index).and_then(|asset| asset.source_id)
                        .ok_or("Select a project source to locate.")?)
                } else {
                    None
                };
                let mut sources = Vec::new();
                for original in &project.media {
                    if selected.is_some_and(|id| original.id.0 != id) {
                        continue;
                    }
                    check()?;
                    let action = if matches!(job, Job::Locate(..)) { RelinkAction::Locate(&path) } else { RelinkAction::Folder(&path) };
                    let report = creator_storage::cc_035::relink_by_digest(ctx, original, action)
                        .map_err(|error| match error {
                            Failure::Cancelled(_) => "Relink search cancelled.",
                            _ => "Could not search this location. Check the drive and permissions.",
                        })?;
                    let state = match report.state {
                        RelinkState::Ready => "Original available",
                        RelinkState::Missing => "Original missing",
                        RelinkState::Changed => "Content changed",
                        RelinkState::Inaccessible => "File inaccessible",
                        RelinkState::Ambiguous => "Multiple matches — choose one",
                        RelinkState::Matched => "Verified match",
                    };
                    let candidates = report.candidates.into_iter().map(|candidate| RelinkFile {
                        path: candidate.file.path,
                        sha256: candidate.file.sha256,
                        bytes: candidate.file.bytes,
                        sampled_sha256: candidate.sampled_sha256,
                        metadata: candidate.metadata.map(|m| (m.format, m.duration_ms, m.width, m.height)),
                        verified: candidate.verified,
                    }).collect::<Vec<_>>();
                    let selection = if candidates.len() == 1 && candidates[0].verified
                        && matches!(report.state, RelinkState::Matched)
                    { Some(0) } else { None };
                    sources.push(RelinkSource {
                        id: original.id.0, original: original.original.path.clone(), state,
                        candidates, selected: selection, notices: report.notices,
                    });
                }
                if sources.is_empty() {
                    return Err("There are no project sources to relink.".into());
                }
                return Ok(Change::RelinkPreview(Arc::new(RelinkPreview { grants: active.grants, project: project_key, sources })));
            }
        }

        // Build the default edit from ordered metadata only. The three clocks
        // let soundtrack and graphics start at zero independently of video.
        if matches!(job, Job::SceneRevision(..) | Job::DeleteMedia(..) | Job::Splices(..)) {
            path = active.file.clone().ok_or("Open the project before editing audio.")?;
        }
        let mut imported = None;

        if matches!(job, Job::Import(..)) {
            if active.file.is_some() && active.project.is_none() {
                // CC-50.03 / CC-52.04 / CC-84.06. Only an explicit reimport
                // grants a legacy entry playback access. Stored paths do not.
                return Ok(Change::Imported(verified_source(&path, None)?, active.grants));
            }
            let asset = match imported_first {
                Some(asset) => asset,
                None => verified_source(&path, None)?,
            };
            let identity = asset
                .identity
                .ok_or("Could not verify the selected source.")?;
            if active
                .items
                .iter()
                .any(|a| a.identity == Some(identity) && a.path != path)
            {
                return Err(
                    "Already imported from a different path. The original was kept.".into(),
                );
            }
            let Some(store) = active.file.clone() else {
                return Ok(Change::Imported(asset, active.grants));
            };
            Arc::make_mut(&mut active.approved).insert(path, identity);
            imported = Some(asset);
            path = store;
        }

        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("ccplist"))
        {
            return match job {
                Job::Open => read_list(path).map(|mut change| {
                    if let Change::Reopened(session) = &mut change { session.grants = active.grants; }
                    change
                }),
                _ => Err("Save this media list as a .ccpro project.".into()),
            };
        }
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("ccp")) {
            return Err("Choose a .ccpro or legacy .ccp project file.".into());
        }
        let result = if let Some(update) = portable_update {
            Ok(update)
        } else if matches!(job, Job::Open) {
            // Open the durable head without reconstructing it from UI fields.
            save_transactional_snapshot(&ctx, ProjectCommand::Open, &path)
        } else {
            let owner;
            let ctx = if new_take {
                let (id, rev) = active.project.ok_or("Recording project unavailable.")?;
                owner = TaskContext {project:Some(id), revision:Some(rev), ..Default::default()};
                &owner
            } else {ctx};
            let expected = Revision(ctx.revision.ok_or("Open the project before editing.")?);
            let plan;
            let mut settings;
            let mut mix_dir = None;
            let mut new_sources = Vec::new();
            let action = 'edit: {match &job {
                // CC-147.03. Commit only the reviewed source against the live
                // head, including projects without a timeline or a runtime.
                Job::SceneRevision(_, tree) => {
                    // CC-147 / CC-158. Keep credential material out of the
                    // project journal, including files imported as helpers.
                    for source in tree.files.values() {
                        check()?;
                        if source.lines().any(|line| {
                            let line = line.to_ascii_lowercase();
                            ["private key-----", "sk-proj-", "ghp_", "github_pat_", "bearer "]
                                .iter().any(|p| line.contains(p))
                                || line.split_whitespace().any(|w| w.contains("sk-") && w.len() > 25)
                                || ["api_key", "apikey", "password", "access_token", "client_secret"]
                                    .iter().any(|p| line.split_once(p).is_some_and(|(_, tail)|
                                        tail.trim_start_matches([' ', '"', '\'']).starts_with(['=', ':'])))
                        }) {
                            return Err("Remove credentials from Python files before saving a revision.".into());
                        }
                    }
                    let snapshot = save_transactional_snapshot(ctx, ProjectCommand::Open, &path)
                        .map_err(|_| "Cannot open the animation project.")?.project;
                    if snapshot.revision != expected || Some(&snapshot.project_id) != active.project.map(|p|p.0.to_string()).as_ref() {
                        return Err("Project changed. Review this scene again.".into());
                    }
                    settings = snapshot.settings;
                    if settings.intent.animation.as_ref() == Some(tree) {
                        return Err("This scene revision is already saved.".into());
                    }
                    settings.intent.animation = Some(tree.clone());
                    EditAction::Settings(&settings)
                }
                Job::DeleteMedia(_, index) => {
                    let id = active.items.get(*index).and_then(|a| a.source_id)
                        .ok_or("This media selection changed.")?;
                    EditAction::RemoveMedia(SourceId(id))
                }
                Job::Splices(_, pieces, combine, lineage) => {
                    let mut descendants = lineage.clone();
                    let mut snapshot = save_transactional_snapshot(ctx, ProjectCommand::Open, &path)
                        .map_err(|_| "Cannot read the timeline.")?
                        .project;
                    if std::mem::take(&mut active.edit_band) {
                        settings=snapshot.settings;
                        let intent=&mut settings.intent;
                        intent.captions.retain(|t|t.format!=BAND);
                        if !active.band.is_empty() {
                            if !snapshot.clips.is_empty() && intent.splices.is_none(){
                                return Err("Caption placement requires a spliced timeline.".into());
                            }
                            if intent.splices.is_none(){intent.splices=active.splices.as_deref().cloned();}
                            let clock=|ticks|Timestamp{ticks,rate:Rate{
                                numerator:48000u32.try_into().unwrap(),denominator:1u32.try_into().unwrap()}};
                            let mut cues=Vec::new();
                            for (start,end,line) in active.band.iter() {
                                check()?;
                                if line.trim().is_empty(){continue;}
                                cues.push(CaptionCue{text:line.trim().to_owned(),scope:Some(TimeSpan{
                                    start:clock(*start),end_exclusive:clock(*end)}),words:vec![],needs_alignment:false});
                            }
                            if cues.is_empty(){return Err("Enter caption text first.".into());}
                            intent.captions.push(SubtitleTrack{format:BAND.into(),language:active.band_locale.clone(),cues});
                        }
                        break 'edit EditAction::Settings(&settings);
                    }
                    if inventory && !additions.is_empty() {
                        settings = snapshot.settings;
                        // Freeze legacy implicit rows before registering any new originals.
                        if snapshot.clips.is_empty() && settings.intent.splices.is_none() {
                            settings.intent.splices = Some(match active.splices.as_deref() {
                                Some(cuts) => cuts.clone(),
                                None => originals(&active.items).ok_or("Reconnect the original before importing.")?,
                            });
                        }
                        for asset in &additions {
                            check()?;
                            let identity = asset.identity.ok_or("Cannot verify the original.")?;
                            if active.items.iter().any(|a| a.source_id == Some(identity.0)) {
                                return Err(format!("{} is already in Project media.", asset.name()));
                            }
                            Arc::make_mut(&mut active.approved).insert(asset.path.clone(), identity);
                            settings.intent.stream_info.insert(identity.0,asset.streams.clone());
                            new_sources.push(source(asset)?);
                        }
                        break 'edit EditAction::ImportBatch(&settings,&new_sources);
                    }
                    // CC-142. Save review metadata without converting raw media
                    // into a timeline or replacing a connected graph.
                    if *active.shots!=snapshot.settings.intent.shots {
                        if snapshot.revision!=expected || !pieces.is_empty() || combine.is_some()
                            || !lineage.is_empty() || retime.is_some() || !additions.is_empty() {
                            return Err("The project changed. Review the shot again.".into());
                        }
                        settings=snapshot.settings;
                        settings.intent.shots=(*active.shots).clone();
                        break 'edit EditAction::Settings(&settings);
                    }
                    if snapshot.revision==expected && !snapshot.clips.is_empty() {
                        // CC-82. Project only the graph roots into the desktop's
                        // 48 kHz editing coordinates. CC-33 applies a single
                        // native edit and CC-29 resolves every dependent lane.
                        // A graph never acquires a parallel serialized timeline.
                        if combine.is_some() || !additions.is_empty() {
                            return Err("Finish the connected clip edit before placing new sources.".into());
                        }
                        let before=active.splices.as_deref().ok_or("No connected clips selected.")?;
                        let timed;
                        let pieces = if let Some((_, track, rate, interval)) = retime {
                            if snapshot.maps.iter().any(|m| !matches!(m.segments.as_slice(), [s]
                                if s.knots.is_empty() && s.from.ticks < s.to.ticks)) {
                                return Err("This source has a hold, replay or variable time map. Choose a constant-speed clip.".into());
                            }
                            timed = creator_timeline::cc_087::retime_with_pitch_preservation(
                                ctx, before, track, rate, true, interval, &mut descendants,
                            ).map_err(|_|"This rate or range cannot preserve the connected media.")?;
                            &timed
                        } else { pieces };
                        if before==pieces {
                            // CC-213. Retain the connected graph when editing only a
                            // destination. An empty clip plan cannot carry its settings.
                            settings=snapshot.settings;
                            settings.intent.buses=(*active.buses).clone();
                            settings.intent.layouts_v1=(*active.layouts_v1).clone();
                            settings.intent.frame_recipe=active.frame_recipe.clone();
                            if let Some(style)=&mut settings.intent.caption_style
                                && active.layouts_v1.caption!=[0;2] {
                                let [x,y]=active.layouts_v1.caption;
                                style.position=Point{x:x as f32/100.,y:y as f32/100.};
                            }
                            break 'edit EditAction::Settings(&settings);
                        }
                        let by_id=before.iter().map(|p|(p.id,p)).collect::<std::collections::BTreeMap<_,_>>();
                        let mut roots=descendants.iter().copied().map(|(a,b)|(b,a)).collect::<std::collections::BTreeMap<_,_>>();
                        let mut next=snapshot.clips.iter().map(|c|c.id.0).chain(snapshot.graphics.iter().map(|g|g.id.0)).max().unwrap_or(0);
                        let mut remaining=by_id.clone();
                        let mut upsert=Vec::new();
                        let stamp=|t:i64,rate:Rate|->Result<Timestamp,String>{
                            let d=48000*i128::from(rate.denominator.get());
                            let value=(i128::from(t)*i128::from(rate.numerator.get())+d/2)/d;
                            Ok(Timestamp{ticks:value.try_into().map_err(|_|"Source time out of range.")?,rate})
                        };
                        for p in pieces {
                            check()?;
                            let mut id=p.id;
                            while let Some(parent)=roots.remove(&id){id=parent;}
                            let old=*by_id.get(&id).ok_or("The connected source changed.")?;
                            let c=&snapshot.clips[id as usize-1];
                            if p.id==id {remaining.remove(&id);}
                            if old==p {continue;}
                            if p.source!=old.source || p.lanes!=old.lanes || p.offset<0 || p.len<=0 || p.start<0 ||
                                p.track!=old.track || p.mix!=old.mix || p.gain!=old.gain {
                                return Err("This operation would break the recording link.".into());
                            }
                            let finish=p.offset.checked_add(p.source_len.unwrap_or(p.len)).ok_or("Invalid source handle.")?;
                            if finish>old.offset+old.source_len.unwrap_or(old.len) && snapshot.media.iter()
                                .find(|a|a.id.0==p.source).and_then(|a|a.metadata.as_ref())
                                .is_none_or(|m|m.duration_ms.saturating_mul(48)<finish as u64) {
                                return Err("Not enough source media for this trim.".into());
                            }
                            let mut clip=c.clone();
                            if p.id!=id {
                                next=next.checked_add(1).ok_or("No free occurrence identifier.")?;
                                clip.id=ClipId(next);
                            }
                            if old.offset!=p.offset {clip.original.start=stamp(p.offset,c.original.start.rate)?;}
                            if old.offset+old.source_len.unwrap_or(old.len)!=finish {
                                clip.original.end_exclusive=stamp(finish,c.original.end_exclusive.rate)?;
                            }
                            if old.start!=p.start {clip.sequence.start=stamp(p.start,c.sequence.start.rate)?;}
                            if old.start+old.len!=p.start+p.len {clip.sequence.end_exclusive=stamp(p.start+p.len,c.sequence.end_exclusive.rate)?;}
                            upsert.push(clip);
                        }
                        let removed=remaining.keys().map(|&id|snapshot.clips[id as usize-1].id).collect();
                        let maps = if retime.is_some() {
                            upsert.iter().map(|clip| TimeMap { clip: clip.id, segments: vec![TimeSegment {
                                sequence: clip.sequence, from: clip.original.start, to: clip.original.end_exclusive,
                                knots: Vec::new(),
                            }] }).collect()
                        } else { Vec::new() };
                        plan=EditPlan{expected,media:vec![],removed,upsert,maps,links:vec![],overlays:vec![],audio:vec![],warnings:vec![]};
                        break 'edit EditAction::Apply(&plan);
                    }
                    if snapshot.revision != expected
                        || !snapshot.clips.is_empty()
                        || !snapshot.audio.is_empty()
                        || !snapshot.settings.intent.locked.is_empty()
                        || snapshot.settings.intent.audio_locked
                    {
                        return Err("Timeline changed or contains locked or unsupported tracks.".into());
                    }
                    let lifted=active.lifted_to_layer.take();
                    if let Some(id)=lifted {
                        // Only this explicit gesture resets occurrence edits.
                        // Track remapping, whole-row moves and trims keep them.
                        Arc::make_mut(&mut active.connections).remove(&id);
                    }
                    snapshot.settings.intent.connections=(*active.connections).clone();
                    let connected=if active.connections.is_empty(){vec![]}else{
                        creator_timeline::cc_086::group_connected_clips(ctx,&snapshot,&[],&[])
                            .map_err(|_|"Cannot connect a clip to itself or one of its descendants.")?.links
                    };
                    settings = snapshot.settings;
                    if active.implicit && settings.intent.splices.is_none() {
                        settings.intent.splices = active.splices.as_deref().cloned();
                    }
                    let mut result = if let Some((raw, track, rate, interval)) = retime {
                        let cuts = settings.intent.splices.as_deref().unwrap_or(raw.as_slice());
                        creator_timeline::cc_087::retime_with_pitch_preservation(ctx, cuts, track, rate, true, interval, &mut descendants)
                            .map_err(|err| match err {
                                Failure::Cancelled(_) => "Speed change cancelled.",
                                Failure::Invalid("Audio overlap") => "Speed change would overlap another audio clip. Move it first.",
                                _ => "Cannot apply this speed to the selected video layer.",
                            })?
                    } else if !additions.is_empty() {
                        let mut base = match settings.intent.splices.clone() {
                            Some(cuts) => cuts,
                            None => originals(&active.items).ok_or("Reconnect the original before adding media.")?,
                        };
                        let mut destination = placement;
                        let choice=active.placement_choice.take();
                        if choice.is_some() && additions.len()!=1 {return Err("Choose one clip for this edit.".into());}
                        let (mode,sound)=choice.unwrap_or(("",true));
                        for asset in &additions {
                            check()?;
                            if destination.is_some_and(|(_, _, at, end)| end.is_some_and(|to| at >= to)) {
                                return Err("The selected range cannot fit another file. Clear the range and retry.".into());
                            }
                            let (lanes, track, at, end) = if let Some(dest) = destination {
                                dest
                            } else {
                                let cut = originals(std::slice::from_ref(asset))
                                    .and_then(|mut cuts| cuts.pop())
                                    .ok_or("No playable media.")?;
                                let at = base
                                    .iter()
                                    .filter(|p| p.track == cut.track && p.lanes & cut.lanes != 0)
                                    .map(|p| p.start + p.len)
                                    .max()
                                    .unwrap_or(0);
                                (cut.lanes, cut.track.unwrap_or_default(), at, None)
                            };
                            // CC-84/85. Probe first, then journal the original and the
                            // row-local replacement together, including on a new draft.
                            let still = creator_probe::is_still(&asset.format);
                            let valid = match lanes {
                                1 | 3 => !still && asset.width > 0,
                                2 => asset.streams.iter().any(|s| s.kind == "audio"),
                                4 => still || asset.width>0 && (scene_movie.is_some() ||
                                    active.layouts_v1.parallax.values().any(|rows|rows.contains(&track))),
                                _ => false,
                            };
                            if !valid || at < 0 || end.is_some_and(|to| to <= at) {
                                return Err("Choose a compatible video, audio file or still image for this row.".into());
                            }
                            let identity = asset.identity.ok_or("Cannot verify the timeline original.")?;
                            let source_id = if let Some(existing) = active.items.iter().find(|a| {
                                a.identity == Some(identity)
                                    && a.inspected
                                    && a.unavailable.is_none()
                                    && active.approved.get(&a.path) == Some(&identity)
                            }) {
                                existing.source_id.unwrap_or(identity.0)
                            } else {
                                Arc::make_mut(&mut active.approved).insert(asset.path.clone(), identity);
                                settings.intent.stream_info.insert(identity.0, asset.streams.clone());
                                new_sources.push(source(asset)?);
                                identity.0
                            };
                            // Explicit Library checkout appends another occurrence of the same
                            // verified original. Keep accidental duplicate import protection.
                            if placement.is_none() && mode != "checkout" && base.iter().any(|p| p.source == source_id) {
                                return Err(format!("{} is already on the timeline. No files added.", asset.name()));
                            }
                            let mut fitted=None;
                            let len = if let Some(movie)=&scene_movie {
                                if let Some(progress)=&scene_progress && let Ok(mut p)=progress.lock() {
                                    p.phase="Updating the timeline";
                                }
                                let binding=&movie.binding;
                                if settings.intent.animation.as_deref()!=Some(&binding.sources)
                                    || asset.width!=binding.width || asset.height!=binding.height {
                                    return Err("Saved scene changed. Render again.".into());
                                }
                                let mode=if replace_scene.is_some(){PlacementMode::Replace}else if lanes==4 {PlacementMode::Overlay}else{PlacementMode::PictureOverVoice};
                                let duration=creator_animation_api::cc_156::plan_animation_placement(
                                    ctx,binding,Revision(binding.source_revision),identity.0,at,mode,if lanes==4 && replace_scene.is_none(){&[]}else{&base}
                                ).map_err(|e|match e {Failure::Invalid(s)=>s,_=>"Animation placement cancelled."})?;
                                settings.intent.animation_media.insert(binding.verification_id.clone(),binding.clone());
                                duration
                            } else if still {
                                end.map_or(5 * 48000, |to| to - at)
                            } else {
                                let ticks = i64::try_from(asset.duration_ms)
                                    .ok()
                                    .and_then(|v| v.checked_mul(48))
                                    .ok_or("Source too long.")?;
                                let span=end.map_or(ticks,|to|to-at);
                                if mode=="fit" {
                                    if span>ticks.saturating_mul(4) || ticks>span.saturating_mul(4) {
                                        return Err("Fit needs a speed outside ¼–4×. Choose Trim or Gap.".into());
                                    }
                                    fitted=(span!=ticks).then_some(ticks);
                                    span
                                }else{
                                    if mode=="trim" && ticks<span {return Err("Clip too short. Choose Fit or Gap.".into());}
                                    if mode=="gap" && ticks<span {
                                        base=creator_timeline::cc_082::plan_magnetic_trim(&base,at+ticks,at+span,1,0,track,&mut descendants);
                                    }
                                    ticks.min(span)
                                }
                            };
                            if len <= 0 || at.checked_add(len).is_none() {
                                return Err("No playable media in this range.".into());
                            }
                            // CC-84 / CC-85. A Video-row import includes embedded
                            // sound by default. Keep the picker destination unchanged
                            // across a mixed batch of sounding and silent sources.
                            let mut incoming = Splice {
                                id: 0,
                                source: source_id,
                                start: 0,
                                offset: 0,
                                len,
                                lanes,
                                source_len: None,
                                paired_audio: None,
                                track: (track != 0).then_some(track),
                                gain: None, mix: None,
                            };
                            incoming.source_len=fitted;
                            if mode=="over" {
                                let row=active.audio_rows.checked_add(2).ok_or("No free graphics row.")?;
                                active.audio_rows+=1;
                                Arc::make_mut(&mut active.track_types).insert(row,"Graphics".into());
                                incoming.lanes=4;
                                incoming.track=Some(row);
                            }
                            if mode=="insert" {
                                base=creator_timeline::cc_082::plan_magnetic_trim(&base,at,at,7,len,0,&mut descendants);
                            }
                            if sound && lanes == 1 && asset.streams.iter().any(|s| s.kind == "audio") {
                                // Only the primary picture and sound can share a splice.
                                // Do not overwrite independent narration, music or effects.
                                let mut occupied = std::collections::BTreeSet::new();
                                let mut present = false;
                                for old in &base {
                                    if old.lanes & 2 == 0 || old.start >= at + len || old.start + old.len <= at {
                                        continue;
                                    }
                                    if old.source == source_id && old.start == at && old.offset == 0 && old.len == len {
                                        present = true;
                                    }
                                    if mode=="over" || track != 0 || old.lanes != 3 {
                                        occupied.insert(old.track.unwrap_or_default());
                                    }
                                }
                                if !present && mode!="over" && track == 0 && !occupied.contains(&0) {
                                    incoming.lanes = 3;
                                } else if !present {
                                    let free = (0..=active.audio_rows.saturating_add(1)).find(|t| {
                                        (*t == 0 || active.track_types.get(t).is_some_and(|kind| kind == "Audio"))
                                            && !occupied.contains(t)
                                            && !active.layer_labels.get(&(2 + u64::from(*t))).is_some_and(String::is_empty)
                                    });
                                    let audio = if let Some(row) = free {
                                        row
                                    } else {
                                        let row = active.audio_rows.checked_add(2).ok_or("Cannot allocate audio row.")?;
                                        active.audio_rows += 1;
                                        Arc::make_mut(&mut active.track_types).insert(row, "Audio".into());
                                        row
                                    };
                                    let sound = Splice {
                                        lanes: 2,
                                        track: (audio != 0).then_some(audio),
                                        ..incoming
                                    };
                                    base = creator_timeline::cc_085::plan_media_placement(&base, at, &[sound], false, &mut descendants);
                                    if mode!="over" {incoming.paired_audio = base.iter().map(|p| p.id).max();}
                                }
                            }
                            if let Some((target,card))=&card_edit {
                                let id=if let Some(id)=target {
                                    let p=base.iter_mut().find(|p|p.id==*id && p.lanes==4).ok_or("Graphic changed.")?;
                                    if !active.poses.get(id).is_some_and(|v|v.card.is_some()) {return Err("Select the graphic again.".into());}
                                    p.source=source_id;
                                    *id
                                }else{
                                    base=creator_timeline::cc_085::plan_media_placement(&base,at,&[incoming],false,&mut descendants);
                                    base.iter().find(|p|p.source==source_id && p.start==at && p.track==incoming.track && p.lanes==4).ok_or("Cannot place group.")?.id
                                };
                                let pose=Arc::make_mut(&mut active.poses).entry(id).or_insert_with(||CanvasPose{
                                    rect:match card.kind.as_str(){"Lower third"=>[0.05,0.64,0.55,0.29333],"Corner mark"=>[0.70,0.05,0.25,0.13333],_=>[0.15,0.31333,0.70,0.37333]},
                                    z:track as i32,..Default::default()});
                                if pose.locked{return Err("Unlock the graphic first.".into());}
                                pose.card=Some(card.clone());
                            }else if let Some(id)=replace_scene {
                                let old=base.iter_mut().find(|p|p.id==id).ok_or("Clip no longer available.")?;
                                let record=settings.intent.scene_placements.get_mut(&id).ok_or("Choose an animation clip.")?;
                                if old.len!=len || old.offset!=0 || old.source_len.is_some() {
                                    return Err("Match the existing clip duration or place as a new animation.".into());
                                }
                                old.source=source_id;
                                record.0=scene_movie.as_ref().ok_or("Missing animation.")?.binding.verification_id.clone();
                            } else {
                                base = creator_timeline::cc_085::plan_media_placement(&base, at, &[incoming], false, &mut descendants);
                                if let Some(movie)=&scene_movie {
                                    let id=base.iter().map(|p|p.id).max().ok_or("Placement failed.")?;
                                    settings.intent.scene_placements.insert(id,(movie.binding.verification_id.clone(),transform.0[0],transform.0[1],transform.1,transform.2));
                                    let (follow,soundtrack)=std::mem::take(&mut active.scene_options);
                                    if follow {
                                        let parent=base.iter().find(|p|p.lanes&1!=0 && Some(p.track.unwrap_or_default())==transform.2 &&
                                            p.start<=at && at<p.start+p.len).ok_or("Choose a recording under the playhead.")?;
                                        let [x,y]=transform.0.map(|v|f32::from(v)/100.);
                                        let z=f32::from(transform.1)/100.;
                                        Arc::make_mut(&mut active.poses).insert(id,CanvasPose{
                                            rect:[0.5+x-z/2.,0.5+y-z/2.,z,z],z:track as i32,
                                            recording:Some((parent.id,[0.,0.,1.])),..Default::default()
                                        });
                                        settings.intent.connections.insert(id,parent.id);
                                    }
                                    if let Some(source)=soundtrack {
                                        let a=active.items.iter().find(|a|a.source_id==Some(source) && a.unavailable.is_none()
                                            && a.streams.iter().any(|s|s.kind=="audio")).ok_or("Reconnect the selected scene audio.")?;
                                        let duration=i64::try_from(a.duration_ms.saturating_mul(48)).unwrap_or(i64::MAX).min(len);
                                        if duration<=0{return Err("Choose audio with a known duration.".into())}
                                        let row=active.audio_rows.checked_add(2).ok_or("No free audio lane.")?;
                                        active.audio_rows+=1;
                                        Arc::make_mut(&mut active.track_types).insert(row,"Audio".into());
                                        let child=id.checked_add(1).ok_or("Cannot allocate the scene soundtrack.")?;
                                        base.push(Splice{id:child,start:at,lanes:2,len:duration,source,track:Some(row),..incoming});
                                        base.sort_by_key(|p|(p.start,p.id));
                                        settings.intent.connections.insert(child,id);
                                    }
                                }
                            }
                            if destination.is_some() { destination = Some((lanes, track, at + len, end)); }
                        }
                        base
                    } else if let Some(selection) = combine {
                        let (from, to, layers) = (selection.start, selection.end, &selection.layers);
                        // CC-41 / CC-85 / CC-119. A checked row is a stable ID,
                        // independent of scroll, sorting and display name.
                        let current = settings
                            .intent
                            .splices
                            .as_ref()
                            .ok_or("Open the timeline first.")?;
                        if from < 0 || from >= to || Some(current) != active.splices.as_deref() {
                            return Err("The selected layers changed. Select them again.".into());
                        }
                        let mut rows = std::collections::BTreeMap::new();
                        let mut selected = Vec::new();
                        for p in current.iter().filter(|p| p.start < to && p.start + p.len > from) {
                            let track = p.track.unwrap_or_default();
                            let mut part = *p;
                            part.lanes = 0;
                            for (mask, base) in [(1, 1), (2, 2), (4, 0)] {
                                let row = if track == 0 { base } else { 2 + u64::from(track) };
                                if p.lanes & mask != 0 && layers.contains(&row) {
                                    part.lanes |= mask;
                                    rows.insert(row, (mask, track));
                                }
                            }
                            if part.lanes != 0 {
                                if part.lanes & 2 == 0 {
                                    part.gain = None; part.mix = None;
                                }
                                selected.push(part);
                            }
                        }
                        // Use the primary row when possible so a complete
                        // picture + sound mix remains a single linked occurrence.
                        let video = rows.values().filter(|r| r.0 == 1).map(|r| r.1).min();
                        let target = rows
                            .values()
                            .filter(|r| r.0 == 2)
                            .map(|r| r.1)
                            .min()
                            .ok_or("Choose a layer with sound.")?;
                        if rows.len() < 2 || video.is_none() && rows.values().any(|r| r.0 == 4) {
                            return Err("Choose video with audio, or two sound layers.".into());
                        }
                        let start = selected
                            .iter()
                            .map(|p| p.start)
                            .min()
                            .ok_or("Choose a range with sound.")?
                            .max(from);
                        let end = selected
                            .iter()
                            .map(|p| p.start + p.len)
                            .max()
                            .unwrap_or(to)
                            .min(to);
                        let mut mix = active.clone();
                        mix.splices = Some(Arc::new(if video.is_some() {
                            creator_timeline::cc_081::resolve_selection_drag(&selected, start, end, 7, 0)
                        } else {
                            selected
                        }));
                        let dir = tempfile::Builder::new()
                            .prefix("ccpro-mix-")
                            .tempdir_in(path.parent().ok_or("Missing project directory.")?)
                            .map_err(|_| "Cannot reserve project mix storage.")?;
                        let output = dir.path().join(if video.is_some() {
                            "Combined.mp4"
                        } else {
                            "Combined audio.wav"
                        });
                        // Clone only the file index, never the media. Use a separate
                        // script directory so Play and Combine can run concurrently.
                        // A cold or busy cache falls back to verified staging.
                        let paths = selection
                            .inputs
                            .try_lock()
                            .ok()
                            .and_then(|cache| cache.as_ref().map(|(_, paths)| paths.clone()))
                            .unwrap_or_default();
                        let mut inputs = (
                            tempfile::tempdir().map_err(|_| "Cannot reserve input storage.")?,
                            paths,
                        );
                        let perf = creator_resources::Settings::load().unwrap_or_default();
                        let budget = creator_resources::Hardware::detect().budget(&perf);
                        use creator_delivery::cc_214::{available_encoders, capture};
                        if video.is_some() {
                            let mut preset = crate::export::State::default();
                            preset.compression = "Fast";
                            let (mut profile, options) = preset.configuration()?;
                            let canvas = mix
                                .splices
                                .iter()
                                .flat_map(|cuts| cuts.iter())
                                .filter(|p| p.lanes & 1 != 0)
                                .filter_map(|p| mix.items.iter().find(|a| a.source_id == Some(p.source)))
                                .max_by_key(|a| u64::from(a.width) * u64::from(a.height))
                                .ok_or("Reconnect the selected video.")?;
                            if let Some(v) = &mut profile.video {
                                v.width = canvas.width.max(16).next_multiple_of(2);
                                v.height = canvas.height.max(16).next_multiple_of(2);
                                v.fps = settings.timeline_rate;
                            }
                            let mut encoders = Vec::new();
                            if perf.mode != creator_resources::Mode::Cpu {
                                let installed = available_encoders(ctx).unwrap_or_default();
                                for (supported, name) in [
                                    (
                                        cfg!(all(target_arch = "aarch64", target_os = "macos")),
                                        "h264_videotoolbox",
                                    ),
                                    (
                                        cfg!(any(target_os = "linux", target_os = "windows")),
                                        "h264_nvenc",
                                    ),
                                    (cfg!(target_os = "windows"), "h264_amf"),
                                ] {
                                    if supported && installed.contains(name) {
                                        encoders.push(name);
                                    }
                                }
                            }
                            let software = options.video_encoder(&profile)?;
                            encoders.push(software);
                            for encoder in encoders {
                                check()?;
                                let (cmd, _) = crate::export::render_splices(
                                    ctx,
                                    &mix,
                                    Some(&output),
                                    budget.threads,
                                    Some((&profile, &options, encoder, None, None)),
                                    None,
                                    &mut inputs,
                                )?;
                                match capture(
                                    ctx,
                                    cmd,
                                    1024,
                                    std::time::Duration::from_secs(86400),
                                    Some((&|_| {}, None)),
                                ) {
                                    Ok(_) => break,
                                    Err(err) if encoder == software => return Err(err),
                                    Err(_) => {
                                        let _ = std::fs::remove_file(&output);
                                    }
                                }
                            }
                        } else {
                            let (cmd, _) = crate::export::render_splices(
                                ctx,
                                &mix,
                                Some(&output),
                                budget.threads,
                                None,
                                Some((false, start, end, 48000, 360, None)),
                                &mut inputs,
                            )?;
                            capture(ctx, cmd, 1024, std::time::Duration::from_secs(86400), Some((&|_| {}, None)))?;
                        }
                        check()?;
                        let asset = verified_source(&output, None)?;
                        let identity = asset.identity.ok_or("Cannot verify the combined clip.")?;
                        if !asset.streams.iter().any(|s| s.kind == "audio")
                            || (asset.width > 0) != video.is_some()
                            || asset.duration_ms.saturating_mul(48) < (end - start) as u64
                        {
                            return Err("The combined clip is incomplete. Original tracks were kept.".into());
                        }
                        let source_id = if let Some(existing) = active.items.iter().find(|a| {
                            a.identity == Some(identity)
                                && a.inspected
                                && a.unavailable.is_none()
                                && active.approved.get(&a.path) == Some(&identity)
                        }) {
                            existing.source_id.unwrap_or(identity.0)
                        } else {
                            std::fs::File::options()
                                .write(true)
                                .open(&output)
                                .and_then(|f| f.sync_all())
                                .map_err(|_| "Cannot save the combined clip.")?;
                            Arc::make_mut(&mut active.approved).insert(output, identity);
                            settings.intent.stream_info.insert(identity.0, asset.streams.clone());
                            new_sources.push(source(&asset)?);
                            mix_dir = Some(dir);
                            identity.0
                        };
                        let mut kept = current.clone();
                        for &(lane, track) in rows.values() {
                            kept = creator_timeline::cc_082::plan_magnetic_trim(&kept, start, end, lane, 0, track, &mut descendants);
                        }
                        let id = current.iter().chain(&kept).map(|p| p.id).max().unwrap_or(0) + 1;
                        let linked = video == Some(0) && target == 0;
                        let clip = Splice {
                            id,
                            source: source_id,
                            start,
                            offset: 0,
                            len: end - start,
                            lanes: if linked { 3 } else { 2 },
                            source_len: None,
                            paired_audio: None,
                            track: (target != 0).then_some(target),
                            gain: None, mix: None,
                        };
                        kept.push(clip);
                        if !linked && let Some(track) = video {
                            kept.push(Splice {
                                id: id + 1,
                                paired_audio: Some(id),
                                lanes: 1,
                                track: (track != 0).then_some(track),
                                ..clip
                            });
                        }
                        kept.sort_by_key(|p| (p.start, p.id));
                        for (&row, &(_, track)) in &rows {
                            if track >= 2 && !kept.iter().any(|p| p.track == Some(track)) {
                                Arc::make_mut(&mut active.layer_labels).insert(row, String::new());
                            }
                        }
                        kept
                    } else {
                        pieces.clone()
                    };
                    if !connected.is_empty(){
                        let index=result.iter().enumerate().map(|(i,p)|(p.id,i)).collect::<std::collections::BTreeMap<_,_>>();
                        let before=settings.intent.splices.iter().flatten().map(|p|(p.id,p)).collect::<std::collections::BTreeMap<_,_>>();
                        let mut segments = std::collections::BTreeMap::<u64, Vec<usize>>::new();
                        if retime.is_some() {
                            for &(parent, child) in &descendants {
                                segments.entry(parent).or_default().push(index[&child]);
                            }
                        }
                        for edge in connected {
                            check()?;
                            let child=edge.child.0 as u64;
                            let Some(&i)=index.get(&child) else{settings.intent.connections.remove(&child);continue};
                            if let Some(parent)=edge.parent {
                                let id=parent.0 as u64;
                                let Some(&j)=index.get(&id) else{return Err(format!("Clip #{child} follows deleted anchor #{id}. Reassign or ungroup it before deleting."))};
                                let old=before[&id];
                                let now=result[j];
                                if let Some(parts) = segments.get(&id) {
                                    // CC-87. Resolve the original event anchor against the
                                    // retained source interval, including a split suffix.
                                    let offset = i128::from(edge.offset.ticks) * i128::from(old.source_len.unwrap_or(old.len)) / i128::from(old.len);
                                    let source_tick = old.offset.checked_add(i64::try_from(offset).map_err(|_|"Invalid attachment offset.")?).ok_or("Invalid attachment offset.")?;
                                    let mut anchor = now;
                                    for &slot in parts {
                                        let part = result[slot];
                                        if part.offset <= source_tick && part.offset > anchor.offset { anchor = part; }
                                    }
                                    let span = anchor.source_len.unwrap_or(anchor.len);
                                    let local = i128::from(source_tick - anchor.offset) * i128::from(anchor.len) / i128::from(span);
                                    result[i].start = i64::try_from(i128::from(anchor.start) + local).map_err(|_|"Group outside timeline.")?;
                                    settings.intent.connections.insert(child, anchor.id);
                                } else if (old.start,old.len)!=(now.start,now.len) {
                                    let local=i128::from(edge.offset.ticks)*i128::from(now.len)/i128::from(old.len);
                                    result[i].start=i64::try_from(i128::from(now.start)+local).map_err(|_|"Group outside timeline.")?;
                                }
                            }else{result[i].start=edge.offset.ticks;}
                            if let Some(parts) = segments.get(&child) {
                                let delta = result[i].start.checked_sub(before[&child].start).ok_or("Invalid linked time.")?;
                                for &slot in parts {
                                    let fragment = &mut result[slot];
                                    fragment.start = fragment.start.checked_add(delta).ok_or("Linked time outside timeline.")?;
                                    settings.intent.connections.insert(fragment.id, child);
                                }
                            }
                        }
                        result.sort_by_key(|p|(p.start,p.id));
                    }
                    // Keep the original role indexes for remaining rows. A
                    // paste into a retired role makes that role visible again.
                    let mut labels = (*active.layer_labels).clone();
                    labels.retain(|row, _| *row <= u64::from(active.audio_rows) + 3);
                    if !labels.is_empty() {
                        for p in &result {
                            let row = p.track.filter(|t| *t != 0).map(|t| 2 + u64::from(t));
                            for (mask, row) in [
                                (1, row.unwrap_or(1)),
                                (4, row.unwrap_or(0)),
                                (2, row.unwrap_or(2)),
                            ] {
                                if p.lanes & mask != 0 && labels.get(&row).is_some_and(String::is_empty) {
                                    labels.remove(&row);
                                }
                            }
                        }
                    }
                    settings.intent.track_types = (*active.track_types).clone();
                    settings
                        .intent
                        .track_types
                        .retain(|track, _| *track <= active.audio_rows.saturating_add(1));
                    settings.intent.layer_labels = labels;
                    settings.intent.audio_rows = active.audio_rows;
                    // CC-82.04. Follow occurrence IDs through the edit before
                    // journaling. Repeated uses of a source need independent
                    // effects and cues. There is no lookup by filename.
                    let intent = &mut settings.intent;
                    intent.shots=(*active.shots).clone();
                    intent.buses=(*active.buses).clone();
                    intent.buses.retain(|track,_|*track<=active.audio_rows.saturating_add(1)
                        && !matches!(intent.track_types.get(track).map(String::as_str), Some("Graphics"|"Video"))
                        && !intent.layer_labels.get(&(u64::from(*track)+2)).is_some_and(String::is_empty));
                    intent.automation=(*active.reviews).clone();
                    intent.chapters=(*active.chapters).clone();
                    creator_graphics::cc_100::plan_cards_and_chapters(ctx,&result,&mut intent.chapters,&descendants)
                        .map_err(|_|"Cannot place these chapters.")?;
                    intent.acoustic = active.acoustic.clone();
                    // CC-92. Split children inherit the original source clock.
                    let indexes=result.iter().enumerate().map(|(i,p)|(p.id,i)).collect::<std::collections::BTreeMap<_,_>>();
                    for (&id,pose) in &intent.poses {
                        if pose.locked && indexes.get(&id).map(|&i| &result[i])!=intent.splices.iter().flatten().find(|p|p.id==id) {
                            return Err("Unlock the affected overlay before changing its timing.".into());
                        }
                    }
                    intent.layouts_v1=(*active.layouts_v1).clone();
                    // CC-92/93. Preserve the original move clock across splits and trims.
                    let layouts=&mut intent.layouts_v1;
                    for moves in std::iter::once(&mut layouts.camera).chain(layouts.saved.iter_mut().map(|l|&mut l.camera)) {
                        if moves.is_empty(){continue;}
                        for &(parent,child) in &descendants {
                            if let Some(paths)=moves.get(&parent).cloned(){moves.insert(child,paths);}
                        }
                        moves.retain(|id,paths| indexes.get(id).is_some_and(|&i|{
                            let p=&result[i];
                            let in_stack=p.lanes==4 && p.track.is_some_and(|t|
                                layouts.parallax.values().any(|rows|rows.contains(&t)));
                            paths.retain(|m|m.end>p.offset && m.start<p.offset.saturating_add(p.source_len.unwrap_or(p.len))
                                && (m.mode!=creator_contracts::domain::CameraMode::Parallax || in_stack));
                            p.lanes&5!=0 && !paths.is_empty()
                        }));
                    }
                    for variant in &mut intent.layouts_v1.saved {
                        check()?;
                        for &(parent,child) in &descendants{
                            if let Some(p)=variant.poses.get(&parent).cloned(){variant.poses.insert(child,p);}
                            if let Some(&f)=variant.focus.get(&parent){variant.focus.insert(child,f);}
                        }
                        variant.poses.retain(|id,_|indexes.get(id).is_some_and(|&i| result[i].lanes==4));
                        variant.focus.retain(|id,f|indexes.get(id).is_some_and(|&i|{
                            let p=&result[i];
                            p.lanes&1!=0 && p.offset<f.1 && p.offset+p.source_len.unwrap_or(p.len)>f.0
                        }));
                    }
                    if let Some(style)=&mut intent.caption_style && intent.layouts_v1.caption!=[0;2]{
                        style.position=Point{x:intent.layouts_v1.caption[0] as f32/100.,y:intent.layouts_v1.caption[1] as f32/100.};
                    }
                    intent.frame_recipe=active.frame_recipe.clone();
                    intent.poses=(*active.poses).clone();
                    for (parent,child) in &descendants {
                        if let Some(mut c)=intent.poses.get(parent).cloned(){
                            c.entrance_sound=None;
                            intent.poses.insert(*child,c);
                        }
                    }
                    intent.poses.retain(|id,_| indexes.get(id).is_some_and(|&i| result[i].lanes==4));
                    if let Some(id)=lifted {
                        let clip=&result[*indexes.get(&id).ok_or("The moved clip is no longer available.")?];
                        // Preserve native card content as the source of this item.
                        // Reset its transform, crop, style, motion and attachments.
                        for poses in std::iter::once(&mut intent.poses)
                            .chain(intent.layouts_v1.saved.iter_mut().map(|v|&mut v.poses)) {
                            if let Some(card)=poses.remove(&id).and_then(|p|p.card) {
                                let rect=match card.kind.as_str() {
                                    "Lower third"=>[0.05,0.64,0.55,0.29333],
                                    "Corner mark"=>[0.70,0.05,0.25,0.13333],
                                    _=>[0.15,0.31333,0.70,0.37333],
                                };
                                poses.insert(id,creator_contracts::domain::CanvasPose {
                                    rect,z:clip.track.unwrap_or_default() as i32,card:Some(card),..Default::default()
                                });
                            }
                        }
                        intent.layouts_v1.camera.remove(&id);
                        for layout in &mut intent.layouts_v1.saved {
                            layout.focus.remove(&id);
                            layout.camera.remove(&id);
                        }
                    }
                    // Validate locked phases and sound placement before journaling.
                    for (&id,pose) in &mut intent.poses {
                        let p=result[indexes[&id]];
                        creator_graphics::cc_098::fit_animation_handles(ctx,pose,p.len)
                            .map_err(|e|match e {Failure::Invalid(s)=>s,_=>"Animation timing cancelled."})?;
                        if let Some((sound,delay))=pose.entrance_sound {
                            let Some(&i)=indexes.get(&sound) else{pose.entrance_sound=None;continue};
                            if result[i].lanes!=2 || result.iter().any(|v|v.paired_audio==Some(sound)) {
                                return Err("Choose a separate sound clip.".into());
                            }
                            let at=p.start.checked_add(delay).filter(|t|*t>=0 && t.checked_add(result[i].len).is_some())
                                .ok_or("The sound would start outside the timeline. Change its delay.")?;
                            result[i].start=at;
                        }
                    }
                    if intent.poses.values().any(|p|p.entrance_sound.is_some()){result.sort_by_key(|p|(p.start,p.id));}
                    // Follow the matching half of the video on a ruler split.
                    // Resolve by lineage and overlap, never by asset filename.
                    let by_id=result.iter().map(|p|(p.id,p)).collect::<std::collections::BTreeMap<_,_>>();
                    for (&id,pose) in &mut intent.poses {
                        let Some((old,reference))=pose.recording else {continue};
                        let Some(child)=by_id.get(&id) else {continue};
                        let overlaps=|p:&&Splice|p.lanes&1!=0 && p.start<child.start+child.len && child.start<p.start+p.len;
                        if by_id.get(&old).is_some_and(overlaps){continue;}
                        if let Some(parent)=descendants.iter().filter(|(a,_)|*a==old)
                            .filter_map(|(_,b)|by_id.get(b).copied()).find(overlaps) {
                            pose.recording=Some((parent.id,reference));
                        } else if !by_id.contains_key(&old) {
                            pose.recording=None;
                        }
                    }
                    intent.focus=(*active.focus).clone();
                    for (parent,child) in &descendants {
                        if let Some(c)=intent.focus.get(parent).copied(){intent.focus.insert(*child,c);}
                    }
                    if !intent.focus.is_empty() {
                        let prior=std::mem::take(&mut intent.focus);
                        for p in result.iter().filter(|p|p.lanes&1!=0) {
                            if let Some(c)=prior.get(&p.id) && c.1>p.offset &&
                                c.0<p.offset.saturating_add(p.source_len.unwrap_or(p.len)) {
                                intent.focus.insert(p.id,*c);
                            }
                        }
                    }
                    // Follow native clip IDs across splits, duplication, movement and undo.
                    for (id,(key,x,y,scale,target)) in active.scene_placements.iter() {
                        if let Some(position)=intent.scene_placements.get_mut(id) && &position.0==key {
                            position.1=*x;
                            position.2=*y;
                            position.3=*scale;
                            position.4=*target;
                        }
                    }
                    for (parent,child) in &descendants {
                        if let Some(binding)=intent.scene_placements.get(parent).cloned() {
                            intent.scene_placements.insert(*child,binding);
                        }
                    }
                    if !intent.scene_placements.is_empty() {
                        let live:std::collections::BTreeMap<_,_>=result.iter().map(|p|(p.id,p)).collect();
                        intent.scene_placements.retain(|id,(key,..)|live.get(id).is_some_and(|p|
                            intent.animation_media.get(key).is_some_and(|b|b.output_digest==p.source)));
                    }
                    if let Some(old) = intent.splices.as_deref()
                        && (!intent.acoustic.is_empty() || !intent.effects.is_empty() || !intent.automation.is_empty()
                            || !intent.captions.is_empty()) && old != result
                    {
                        use std::collections::BTreeMap;
                        let previous: BTreeMap<_,_> = old.iter().map(|p| (p.id,p)).collect();
                        let live: BTreeMap<_,_> = result.iter().map(|p| (p.id,p)).collect();
                        let mut children = BTreeMap::<u64,Vec<&Splice>>::new();
                        let mut origins = BTreeMap::new();
                        for (parent, child) in descendants {
                            check()?;
                            let root = origins.get(&parent).copied().unwrap_or(parent);
                            origins.insert(child, root);
                            if let (Some(p),Some(q)) = (previous.get(&root),live.get(&child))
                                && p.source == q.source && child != root {
                                children.entry(root).or_default().push(*q);
                            }
                        }
                        for p in old {
                            if let Some(q) = live.get(&p.id) && p.source == q.source {
                                children.entry(p.id).or_default().push(*q);
                            }
                        }
                        for effect in std::mem::take(&mut intent.acoustic) {
                            for q in children.get(&effect.clip).into_iter().flatten().filter(|q|q.lanes&2!=0) {
                                let start=effect.start.max(q.offset);
                                let end=effect.end.min(q.offset+q.source_len.unwrap_or(q.len));
                                if start<end {
                                    intent.acoustic.push(creator_contracts::domain::AcousticEdit{clip:q.id,start,end,..effect});
                                }
                            }
                        }
                        intent.acoustic.sort_by_key(|e|(e.clip,e.start));
                        intent.acoustic.dedup();
                        // Visual camera, mask and pointer edits are anchored
                        // to the occurrence's source clock. Keep the stack
                        // ordered and avoid copying it onto detached audio.
                        let targets = |id: ClipId| {
                            let id = id.0 as u64;
                            let lane = previous.get(&id).map_or(0, |p|
                                if p.lanes == 3 { 1 } else { p.lanes });
                            children.get(&id).into_iter().flatten()
                                .filter(move |p| p.lanes & lane != 0)
                                .map(|p| ClipId(u128::from(p.id)))
                        };
                        for effect in std::mem::take(&mut intent.effects) {
                            check()?;
                            for target in targets(effect.target) {
                                intent.effects.push(ProjectEffect { target, ..effect.clone() });
                            }
                        }
                        for decision in std::mem::take(&mut intent.automation) {
                            check()?;
                            for target in targets(decision.target) {
                                intent.automation.push(AutomationDecision { target, ..decision.clone() });
                            }
                        }
                        // Word-linked cues follow speech through the same
                        // rational source map as picture and sound. A manual
                        // cue with no word links remains pinned in sequence time.
                        let words: BTreeMap<_,_> = intent.words.iter().map(|w| (w.id.0,w)).collect();
                        let ticks = |t: Timestamp| i64::try_from(i128::from(t.ticks)
                            * i128::from(t.rate.denominator.get()) * 48_000
                            / i128::from(t.rate.numerator.get())).map_err(|_| "Invalid caption time.");
                        let rate = Rate { numerator: 48000u32.try_into().unwrap(), denominator: 1u32.try_into().unwrap() };
                        let mut by_source = BTreeMap::<_, Vec<&Splice>>::new();
                        for p in old { by_source.entry(p.source).or_default().push(p); }
                        // CC-31.04. Compute the actual holes in retained source
                        // coverage. A split, move or rate change alone is not a cut.
                        let mut removed = Vec::<(i64,i64)>::new();
                        if intent.captions.iter().any(|t| t.cues.iter().any(|c| c.words.is_empty())) {
                            let picture = old.iter().any(|p| p.lanes & 1 != 0 && p.track.is_none());
                            for p in old {
                                check()?;
                                let lane = if p.lanes & 1 != 0 && p.track.is_none() {
                                    1
                                } else if p.lanes & 2 != 0 && (!picture || p.track.is_some_and(|row|
                                    intent.track_types.get(&row).is_some_and(|role| role=="Narration"))) {
                                    2
                                } else { continue };
                                let len = p.source_len.unwrap_or(p.len);
                                let end = p.offset + len;
                                let project = |t: i64| p.start + (i128::from(t - p.offset)
                                    * i128::from(p.len) / i128::from(len)) as i64;
                                let mut kept: Vec<_> = children.get(&p.id).into_iter().flatten()
                                    .filter(|q| q.lanes & lane != 0)
                                    .map(|q| (q.offset.max(p.offset),end.min(q.offset.saturating_add(q.source_len.unwrap_or(q.len)))))
                                    .filter(|(a,b)| a < b).collect();
                                kept.sort_unstable();
                                let mut cursor = p.offset;
                                for (a,b) in kept.into_iter().chain([(end,end)]) {
                                    if cursor < a && project(cursor) < project(a) { removed.push((project(cursor),project(a))); }
                                    cursor = cursor.max(b);
                                }
                            }
                            removed.sort_unstable();
                            // Audio-only rows can overlap. Use a prefix maximum
                            // so each caption requires only a binary search.
                            let mut last = 0;
                            for (_,end) in &mut removed {
                                last = last.max(*end);
                                *end = last;
                            }
                        }
                        for track in &mut intent.captions {
                            for mut cue in std::mem::take(&mut track.cues) {
                                check()?;
                                if cue.needs_alignment {
                                    track.cues.push(cue);
                                    continue;
                                }
                                if cue.words.is_empty() && let Some(span) = cue.scope {
                                    let (a,b) = (ticks(span.start)?,ticks(span.end_exclusive)?);
                                    let n = removed.partition_point(|&(start,_)| start < b);
                                    if n > 0 && removed[n-1].1 > a {
                                        cue.needs_alignment = true;
                                    }
                                }
                                let Some((span,parts)) = cue.scope.zip(cue.words.first()
                                    .and_then(|id| words.get(&id.0)).and_then(|w| by_source.get(&w.source.0)))
                                else { track.cues.push(cue); continue; };
                                let (start,end) = (ticks(span.start)?,ticks(span.end_exclusive)?);
                                let overlap = |p: &&&Splice| p.start < end && p.start+p.len > start;
                                let lane = if parts.iter().filter(overlap).any(|p| p.lanes & 2 != 0) { 2 } else { 1 };
                                let mut matched = false;
                                for &p in parts.iter().filter(overlap).filter(|p| p.lanes & lane != 0) {
                                    check()?;
                                    let cut = creator_timeline::cc_081::resolve_selection_drag(
                                        std::slice::from_ref(p), start, end, 7, 0);
                                    let Some(part) = cut.first() else { continue; };
                                    matched = true;
                                    for q in children.get(&p.id).into_iter().flatten().filter(|q| q.lanes & lane != 0) {
                                        let duration = q.source_len.unwrap_or(q.len);
                                        let a = part.offset.max(q.offset);
                                        let b = (part.offset + part.source_len.unwrap_or(part.len)).min(q.offset+duration);
                                        if a >= b { continue; }
                                        let project = |t| Timestamp { rate, ticks: q.start +
                                            (i128::from(t - q.offset) * i128::from(q.len) / i128::from(duration)) as i64 };
                                        let mut linked = cue.clone();
                                        linked.words.retain(|id| words.get(&id.0).is_some_and(|w| w.source.0 == p.source
                                            && w.timing.is_none_or(|t| ticks(t.start).is_ok_and(|n| n < b)
                                                && ticks(t.end_exclusive).is_ok_and(|n| n > a))));
                                        if !linked.words.is_empty() && project(a).ticks < project(b).ticks {
                                            linked.scope = Some(TimeSpan { start: project(a), end_exclusive: project(b) });
                                            track.cues.push(linked);
                                        }
                                    }
                                }
                                if !matched { track.cues.push(cue); }
                            }
                            track.cues.sort_by_key(|c| c.scope.and_then(|t| ticks(t.start).ok()).unwrap_or(i64::MAX));
                            track.cues.dedup_by(|a,b| !a.words.is_empty() && a == b);
                        }
                    }
                    // CC-89. Follow a translated pair, never rebind to other media at
                    // the old time. A disruptive recut retires its effect in the same undo.
                    if let Some(id)=lifted {
                        // Filter after the split/lineage pass so the component
                        // remaining on the original layer keeps its own edits.
                        let intent=&mut settings.intent;
                        intent.focus.remove(&id);
                        intent.effects.retain(|e|e.target.0!=u128::from(id));
                        intent.automation.retain(|e|e.target.0!=u128::from(id));
                        intent.acoustic.retain(|e|e.clip!=id);
                        if let Some((_,x,y,scale,target))=intent.scene_placements.get_mut(&id) {
                            (*x,*y,*scale,*target)=(0,0,100,None);
                        }
                    }
                    let mut transitions = active.transitions.clone();
                    if let Some(id)=lifted {
                        transitions.retain(|t|t.left!=id && t.right!=id);
                    }
                    let unchanged = settings.intent.splices.as_deref() == Some(result.as_slice());
                    if !transitions.is_empty() && !settings.intent.effects.is_empty() {
                        return Err("Remove or bypass protected source effects before adding a transition.".into());
                    }
                    // Keep the duration on each side of a cut relative to
                    // the actual outgoing tail and incoming head. A ripple
                    // can change both while the first start stays fixed.
                    let old=settings.intent.splices.as_deref().unwrap_or_default();
                    let prior=|id|active.occurrence_index.get(&id).and_then(|&i|old.get(i))
                        .filter(|p|p.id==id).or_else(||old.iter().find(|p|p.id==id));
                    let mut blocked=None;
                    transitions.retain_mut(|t| {
                        let mut keep_pair=false;
                        if !unchanged && let (Some(a),Some(b),Some(&left),Some(&right))=
                            (prior(t.left),prior(t.right),by_id.get(&t.left),by_id.get(&t.right))
                            && a.source==left.source && b.source==right.source {
                            keep_pair=a.track==left.track && b.track==right.track &&
                                a.lanes&left.lanes&5!=0 && b.lanes&right.lanes&5!=0;
                            if t.left==t.right {
                                let shift=if t.end==a.start+a.len && t.start>a.start {
                                    left.start+left.len-t.end
                                }else{left.start-a.start};
                                t.start=(t.start+shift).max(left.start);
                                t.end=if t.end==a.start+a.len {left.start+left.len}
                                    else{(t.end+shift).min(left.start+left.len)};
                            }else{
                                let before=a.start+a.len-t.start;
                                let after=t.end-b.start;
                                t.start=left.start+(left.len-before).max(0);
                                t.end=right.start+right.len.min(after);
                            }
                        }
                        match creator_timeline::cc_089::plan_cut_transition(&result,(t.start,t.end),None,Some(t),t.style,
                            |p| active.source_index.get(&p.source).and_then(|&i|active.items.get(i))
                                .or_else(||active.items.iter().find(|a|a.source_id.or_else(||a.identity.map(|i|i.0))==Some(p.source)))
                                .map(|a|(a.duration_ms as i64).saturating_mul(48))) {
                            Ok((plan,..))=>{
                                // The handle fit can change on a resize. Preserve
                                // the chosen style and the user's bypass decision.
                                *t=creator_contracts::domain::Transition{bypass:t.bypass,..plan};
                                true
                            }
                            Err(reason)=>{
                                if keep_pair {blocked=Some(reason);}
                                false
                            }
                        }
                    });
                    if let Some(reason)=blocked {
                        return Err(format!("Move would lose a transition. {reason}"));
                    }
                    if unchanged && transitions != active.transitions {
                        return Err("The cut changed. Select the range again.".into());
                    }
                    transitions.sort_by_key(|t|t.start);
                    settings.intent.transitions=transitions;
                    settings.intent.splices = Some(result);
                    match new_sources.as_slice() {
                        [] => EditAction::Settings(&settings),
                        [media] => EditAction::PlaceMedia(&settings, media),
                        batch => EditAction::PlaceBatch(&settings, batch),
                    }
                }
                Job::Undo(_) => EditAction::Undo,
                Job::Redo(_) => EditAction::Redo,
                Job::ApplyRelink(..) => EditAction::Relink(&relinked),
                Job::Import(..) => {
                    plan = EditPlan {
                        expected,
                        media: vec![source(imported.as_ref().ok_or("No media selected.")?)?],
                        removed: Vec::new(),
                        upsert: Vec::new(),
                        maps: Vec::new(),
                        links: Vec::new(),
                        overlays: Vec::new(),
                        audio: Vec::new(),
                        warnings: Vec::new(),
                    };
                    EditAction::Apply(&plan)
                }
                _ => return Err("No project edit selected.".into()),
            }};
            let request = EditRequest {
                expected,
                action,
                scope: &Selection::WholeVideo,
                locked: &[],
                audio_locked: false,
                retention: HistoryRetention::KeepAll,
            };
            check()?;
            let result=save_transactional_snapshot(ctx, ProjectCommand::Edit(&request), &path);
            if result.is_ok() && let Some(dir)=mix_dir {
                // Keep the immutable WAV or MP4 across undo and redo.
                let _=dir.keep();
            }
            result
        };
        let update = result.map_err(|error| match error {
            Failure::Unavailable("CC-33") if matches!(job, Job::Undo(_) | Job::Redo(_)) => {
                "There are no more edits in this direction."
            }
            Failure::Invalid(_) if matches!(job, Job::SceneRevision(..)) => {
                "Cannot save this revision. Check portable filenames, source size and project version."
            }
            Failure::Invalid(_) => {
                "The project changed or is invalid. Reopen a valid project to continue."
            }
            Failure::Cancelled(_) => "Project action cancelled.",
            _ => "Project unavailable. Check file permissions and free space, then retry.",
        })?;
        let project = update.project;
        let track=project.settings.intent.captions.iter().find(|t|t.format==BAND);
        active.band_locale=track.map(|t|t.language.clone()).unwrap_or_default();
        let ticks=|t:Timestamp| (i128::from(t.ticks)*48000*i128::from(t.rate.denominator.get())
            /i128::from(t.rate.numerator.get())).clamp(0,i64::MAX as i128) as i64;
        active.band=Arc::new(track.into_iter().flat_map(|t|&t.cues).filter_map(|cue|{
            let span=cue.scope?;
            (!cue.needs_alignment).then(||(ticks(span.start),ticks(span.end_exclusive),cue.text.clone()))
        }).collect());
        active.caption_review_ms = project.settings.intent.captions.iter()
            .flat_map(|t| &t.cues)
            .filter(|cue| cue.needs_alignment)
            .map(|cue| cue.scope.map_or(0, |scope| {
                let t = scope.start;
                let ms = i128::from(t.ticks) * i128::from(t.rate.denominator.get()) * 1000
                    / i128::from(t.rate.numerator.get());
                ms.clamp(0, i128::from(u64::MAX)) as u64
            })).min();
        let review_captions = active.caption_review_ms.is_some();
        const REVIEW: &str = "Caption timing needs review. The original text was kept. Check alignment before using the captions.";
        if matches!(job, Job::Open | Job::ResolvePortable(_)) {
            if review_captions {
                active.job_notice = Some(REVIEW);
            } else if project.settings.intent.legacy_import.as_ref().is_some_and(|import| !import.titles.is_empty()) {
                active.job_notice = Some("Legacy titles preserved for review. Preview omits them and export is blocked.");
            }
        }
        let id = project
            .project_id
            .parse::<u128>()
            .map_err(|_| "Unsupported project identity.")?;
        if id.to_string() != project.project_id {
            return Err("Unsupported project identity.".into());
        }
        active.project = Some((id, project.revision.0));
        active.versions_loaded = None;
        let rate = project.settings.timeline_rate;
        active.frame_ticks = (48_000 * i64::from(rate.denominator.get()) + i64::from(rate.numerator.get()) / 2)
            / i64::from(rate.numerator.get());
        active.transcript = Arc::new(project.settings.intent.words.iter().filter_map(|word| {
            let span = word.timing.as_ref()?;
            let ticks = |t: creator_contracts::domain::Timestamp| i64::try_from(
                i128::from(t.ticks) * i128::from(t.rate.denominator.get()) * 48_000
                / i128::from(t.rate.numerator.get())).ok();
            Some((word.source.0, word.text.clone(), ticks(span.start)?, ticks(span.end_exclusive)?))
        }).collect());
        active.trade_show = Arc::new(project.settings.intent.trade_show.clone());
        active.audio_rows = project.settings.intent.audio_rows;
        active.acoustic = project.settings.intent.acoustic.clone();
        if active.animation != project.settings.intent.animation {
            active.animation = project.settings.intent.animation.clone();
        }
        active.scene_media=Arc::new(project.settings.intent.animation_media.clone());
        active.layouts_v1=Arc::new(project.settings.intent.layouts_v1.clone());
        if active.layouts_v1.caption==[0;2] && let Some(style)=&project.settings.intent.caption_style {
            let xy=&style.position;
            Arc::make_mut(&mut active.layouts_v1).caption=[xy.x,xy.y].map(|n|(n*100.).round().clamp(0.,100.) as u8);
        }
        active.frame_recipe=project.settings.intent.frame_recipe.clone();
        active.poses=Arc::new(project.settings.intent.poses.clone());
        active.focus=Arc::new(project.settings.intent.focus.clone());
        active.scene_placements=Arc::new(project.settings.intent.scene_placements.clone());
        active.transitions = project.settings.intent.transitions.clone();
        active.layer_labels = Arc::new(project.settings.intent.layer_labels.clone());
        active.locked_clips = Arc::new(project.settings.intent.locked.iter().map(|id| id.0).collect());
        active.audio_locked = project.settings.intent.audio_locked;
        active.track_types = Arc::new(project.settings.intent.track_types.clone());
        active.connections=Arc::new(project.settings.intent.connections.clone());
        active.reviews=Arc::new(project.settings.intent.automation.clone());
        active.chapters=Arc::new(project.settings.intent.chapters.clone());
        active.buses=Arc::new(project.settings.intent.buses.clone());
        active.shots=Arc::new(project.settings.intent.shots.clone());
        active.splices = project.settings.intent.splices.clone().map(Arc::new);
        if active.splices.is_none() && !project.clips.is_empty() {
            active.splices=project_roots(&project).map(Arc::new);
        }
        active.implicit = false;
        let mut rows = Vec::new();
        let mut counts = [0; 6];
        // The same index drives both depth labels and the visible stacking order.
        let depths=active.layouts_v1.parallax.iter().flat_map(|(&first,rows)|
            rows.iter().enumerate().map(move |(slot,&track)|
                (u64::from(track)+2,(rows.len()-slot,(u64::from(first)+2,slot)))))
            .collect::<std::collections::BTreeMap<_,_>>();
        for id in 0..=3 + u64::from(active.audio_rows) {
            let role = if id < 4 {
                id as usize
            } else {
                match active.track_types.get(&((id - 2) as u32)).map(String::as_str) {
                    Some("Graphics") => 0,
                    Some("Video") => 1,
                    Some("Music") => 3,
                    Some("Narration") => 4,
                    Some("Effects") => 5,
                    None if id == 4 || id == 5 => id as usize,
                    _ => 2,
                }
            };
            let kind = ["Graphics", "Video", "Audio", "Music", "Narration", "Effects"][role];
            counts[role] += 1;
            let slot=depths.get(&id).map(|d|d.0);
            let label = active.layer_labels.get(&id).cloned().unwrap_or_else(|| {
                if let Some(index)=slot{return format!("Layer {index}")}
                if counts[role] == 1 {
                    kind.to_owned()
                } else if role == 2 && id > 5 && active.track_types.range(..=((id - 2) as u32)).next().is_none()
                {
                    format!("Audio {}", id - 1)
                } else {
                    format!("{kind} {}", counts[role])
                }
            });
            if !label.is_empty() {
                rows.push((role, (id, label, kind)));
            }
        }
        rows.sort_by_key(|(role, (id, ..))| {
            let depth=depths.get(id).map_or((*id,0),|d|d.1);
            (*role, if *role < 2 { (u64::MAX - depth.0,usize::MAX-depth.1) } else { (*id,0) })
        });
        active.rows = Arc::new(rows.into_iter().map(|(_, row)| row).collect());
        active.sequence_seconds = (!project.clips.is_empty()).then(|| {
            project.clips.iter().map(|clip| clip.sequence.end_exclusive)
                .chain(project.audio.iter().map(|track| track.scope.end_exclusive))
                .map(|end| end.ticks as f64 * end.rate.denominator.get() as f64
                    / end.rate.numerator.get() as f64)
                .fold(0., f64::max)
        });
        if let Some(pieces) = &active.splices {
            active.sequence_seconds = Some(pieces.iter().map(|p|p.start+p.len).max().unwrap_or(0) as f64/48000.);
        }
        // A new/opened/edited head must earn its own exact canonical key.
        active.history_fingerprint = None;
        // CC-34.03–04. Only inspect job metadata here. Reclaiming an
        // expired attempt requires the source grant from a fresh import.
        // Failure to read the queue must not hide a valid document.
        if matches!(job, Job::Open | Job::ResolvePortable(_)) {
            let owner = TaskContext {
                project: Some(id),
                revision: Some(project.revision.0),
                ..TaskContext::default()
            };
            active.job_notice = active.job_notice.or(match creator_storage::cc_034::recover_expired_jobs(
                &owner,
                &path,
                std::time::SystemTime::now(),
                JobAction::Inspect,
            ) {
                Ok(jobs)
                    if jobs.iter().any(|j| {
                        j.handle.revision == project.revision
                            && j.scope == "analysis:whole-source"
                            && matches!(
                                j.state,
                                JobState::Queued | JobState::Running | JobState::Failed
                            )
                    }) =>
                {
                    Some("Unfinished analysis. Import the original again to retry.")
                }
                Ok(_) => None,
                Err(_) => Some("Project opened. Reopen to retry reading background jobs."),
            });
        }
        active.file = Some(path);
        active.dirty = recovered_changes || historical_access.is_some()
            || !matches!(job, Job::Open | Job::ResolvePortable(_));
        if !matches!(job, Job::Open | Job::ResolvePortable(_)) {
            active.active_version = None;
            active.history_access = None;
        }
        active.maintenance_pending = update.maintenance_pending;
        // CC-51 / CC-54. Warm State Manager on the file worker with the
        // already validated document. An unavailable catalog must never
        // prevent opening the project. The menu retries a failed read.
        if !restoring && matches!(job, Job::Open | Job::ResolvePortable(_))
            && let Ok(warm) = history::refresh(ctx, active.clone(), Some((&project, update.document_digest)))
        {
            active = warm;
        }
        // CC-50.06. Rebuild the view from the committed head only. An
        // imported path must match both the authorized path and digest.
        let selected = imported
            .as_ref()
            .or_else(|| active.selected.and_then(|i| active.items.get(i)));
        let mut items = Vec::with_capacity(project.media.len());
        let mut selection = None;
        // CC-35.06. A cancellation arriving after the transaction committed
        // cannot hide its new head from the editor. Inspect only local status
        // while constructing the already committed response.
        let status_context = TaskContext {
            project: Some(id),
            revision: Some(project.revision.0),
            ..TaskContext::default()
        };
        for media in project.media {
            // CC-35.01. Missing status never removes the saved reference and
            // does not grant the UI permission to inspect the file's contents.
            let unavailable = match creator_storage::cc_035::relink_by_digest(&status_context, &media, RelinkAction::Inspect) {
                Ok(report) => match report.state {
                    RelinkState::Ready | RelinkState::Matched => None,
                    RelinkState::Missing => Some("Missing original"),
                    RelinkState::Changed => Some("Original changed"),
                    RelinkState::Inaccessible => Some("Original inaccessible"),
                    RelinkState::Ambiguous => Some("Original needs review"),
                },
                Err(_) => Some("Original unavailable"),
            };
            let original = media.original;
            let identity = (original.sha256, original.bytes);
            let inspected = active.approved.get(&original.path) == Some(&identity);
            if selected.is_some_and(|a| a.source_id == Some(media.id.0)
                || (a.path == original.path && a.identity == Some(identity))) {
                selection = Some(items.len());
            }
            let metadata = media.metadata;
            let streams = project.settings.intent.stream_info.get(&media.id.0).cloned()
                .unwrap_or_else(|| media.streams.iter().map(|stream| creator_probe::StreamInfo {
                index: stream.index,
                kind: if stream.geometry.is_some() { "video" } else { "audio" }.into(),
                codec: stream.codec.clone(),
                time_base_num: stream.time_base.denominator.get(),
                time_base_den: stream.time_base.numerator.get(),
                duration_ts: None,
                width: stream.geometry.as_ref().map_or(0, |rect| rect.width as u32),
                height: stream.geometry.as_ref().map_or(0, |rect| rect.height as u32),
                frame_rate_num: 0, frame_rate_den: 0, sample_rate: 0, channels: 0,
                rotation: 0, alpha: false, premultiplied: None,
            }).collect());
            items.push(Asset {
                path: original.path,
                display_name: media.display_name,
                inspected,
                identity: Some(identity),
                source_id: Some(media.id.0),
                sampled_sha256: media.sampled_sha256,
                unavailable,
                width: metadata.as_ref().map_or(0, |m| m.width),
                height: metadata.as_ref().map_or(0, |m| m.height),
                streams,
                duration_ms: metadata.as_ref().map_or(0, |m| m.duration_ms),
                format: metadata.map_or_else(String::new, |m| m.format),
            });
        }
        // CC-50.06. A shared timeline chooses its own transport on open.
        // A successful history change may keep the previous selection.
        active.selected = if matches!(job, Job::Open | Job::New | Job::ResolvePortable(_)) {
            None
        } else {
            selection.or_else(|| items.len().checked_sub(1))
        };
        if items.len() > 1
            && active.splices.is_none()
            && project.clips.is_empty()
            && project.audio.is_empty()
            && project.graphics.is_empty()
            && project.attachments.is_empty()
            && project.maps.is_empty()
            && project.settings.layouts.is_empty()
            && let Some(cuts) = originals(&items)
        {
            active.implicit = true;
            active.sequence_seconds = cuts
                .iter()
                .map(|p| p.start + p.len)
                .max()
                .map(|t| t as f64 / 48000.);
            active.splices = Some(Arc::new(cuts));
        }
        let mut index = std::collections::BTreeMap::<u64, Vec<usize>>::new();
        let mut overlays = Vec::new();
        let mut occurrences = std::collections::BTreeMap::new();
        for (i,p) in active.splices.iter().flat_map(|v| v.iter()).enumerate() {
            occurrences.insert(p.id, i);
            if p.lanes == 4 {
                overlays.push((p.start, p.start.saturating_add(p.len), i));
            }
            if i % 1024 == 0 { check()?; }
            if let Some(track) = p.track.filter(|t|*t!=0) {
                index.entry(2+u64::from(track)).or_default().push(i);
            } else {
                for (lane, row) in [(1,1),(2,2),(4,0)] {
                    if p.lanes & lane != 0 {index.entry(row).or_default().push(i);}
                }
            }
        }
        overlays.sort_unstable_by_key(|&(start, _, slot)| (start, slot));
        let mut max_end = i64::MIN;
        for (_, end, _) in &mut overlays {
            max_end = max_end.max(*end);
            *end = max_end;
        }
        active.overlay_intervals = Arc::new(overlays);
        active.occurrence_index = Arc::new(occurrences);
        active.row_index=Arc::new(index);
        active.source_index=Arc::new(items.iter().enumerate().filter_map(|(i,a)|
            a.source_id.or_else(||a.identity.map(|v|v.0)).map(|key|(key,i))).collect());
        active.items = Arc::new(items);
        if sample {
            check()?;
            active.job_notice = Some("Sample project. Select a range to try an edit. Save to keep your own copy.");
            return Ok(Change::Reopened(active));
        }
        match job {
            Job::Open | Job::New | Job::ResolvePortable(_) => Ok(Change::Reopened(active)),
            Job::SceneRevision(..) => Ok(Change::Edited(active, "Scene revision saved.")),
            Job::DeleteMedia(..) => Ok(Change::Edited(active, "Media removed from project. Original file kept.")),
            Job::Splices(..) if inventory => Ok(Change::Edited(active, "Media imported. Choose Add to timeline when ready.")),
            Job::Splices(..) | Job::Redo(_) if review_captions => Ok(Change::Edited(active, REVIEW)),
            Job::Splices(..) => Ok(Change::Edited(active, "Timeline updated. Use Move clip to reposition a clip.")),
            Job::Undo(_) => Ok(Change::Edited(active, "Edit undone")),
            Job::Redo(_) => Ok(Change::Edited(active, "Edit restored")),
            Job::ApplyRelink(..) => Ok(Change::Edited(active, "Originals relinked. Undo restores the previous references.")),
            _ if take => Ok(Change::Edited(active, "Recording added. Save the project to include the HD MP4.")),
            _ => Ok(Change::Edited(active, "Project saved")),
        }
    })
    .await
    .map_err(|_| "Project operation interrupted. Reopen to verify the last commit.".to_owned())?;
    // CC-50/51. Keep public document names local to this user. Never offer
    // an extracted workspace, failed operation or historical snapshot.
    if !restoring && let Ok(Change::Reopened(s) | Change::Saved(s)) = &reply
        && let Some(path) = s.document.clone().or_else(|| s.file.clone().filter(|_| s.workspace.is_none()))
    {
        let saved = tokio::task::spawn_blocking(move || -> Option<()> {
            let path = std::path::absolute(path).ok()?;
            let database = creator_resources::Settings::path().ok()?.with_file_name("recent-projects-v1.sqlite3");
            std::fs::create_dir_all(database.parent()?).ok()?;
            let mut db = rusqlite::Connection::open(database).ok()?;
            db.busy_timeout(std::time::Duration::from_millis(250)).ok()?;
            let tx = db.transaction().ok()?;
            tx.execute_batch("CREATE TABLE IF NOT EXISTS recent(id INTEGER PRIMARY KEY, path TEXT UNIQUE NOT NULL)").ok()?;
            tx.execute("INSERT OR REPLACE INTO recent(path) VALUES (?1)", [path.to_str()?]).ok()?;
            tx.execute("DELETE FROM recent WHERE id NOT IN (SELECT id FROM recent ORDER BY id DESC LIMIT 5)", []).ok()?;
            tx.commit().ok()
        }).await;
        if !matches!(saved, Ok(Some(()))) {
            eprintln!("CC-51 · Could not update recent projects.");
        }
    }
    reply
}
