//! CC-213 / CC-214 / CC-216 / CC-221. Frozen, cancellable desktop delivery.
//! Every source read needs the active session's explicit content grant.

use crate::{Editor, Message, Session};
use creator_contracts::{TaskContext, domain::*};
use creator_delivery::cc_214::EncodingOptions;
use iced::Task;
use std::{path::PathBuf, sync::{Arc, atomic::Ordering}, time::Duration};

pub const PRESETS: [&str;13] = ["Maximum Quality (4K)", "High Quality (1080p)", "Web Optimized", "Social Media Optimized", "Small File Size", "Custom Configuration",
    "Source dimensions","YouTube · Landscape","Shorts / Reels · Vertical","LinkedIn · Feed","Square","Classic · 4:3","Lightweight chat"];
#[derive(Debug, Clone)]
pub enum Msg {
    Open,
    MatchRecording(bool),
    Preset(&'static str),
    Select(&'static str, &'static str),
    Text(&'static str, String),
    Start,
    Prepared(u64, String, Option<PathBuf>),
    PlayConversion,
    Usage(u64, f32, u64, [Option<u8>; 3]),
    Cancel,
    Writing(u64, u64, &'static str, u64, u64),
    Progress(u64,u64,u64,Duration,&'static str),
    Finished(u64,Option<(u128,u64)>,Result<Option<(PathBuf, bool)>,String>),
    OpenOutput(bool),
    Opened(Result<(),String>),
}
// CC-214. Per-editor LRU of published bytes, keyed by the entire frozen
// document and delivery policy. Never retain decoded UHD frame sequences.
type ExportCache = Arc<std::sync::Mutex<std::collections::VecDeque<([u8;32], Arc<Vec<u8>>, [u8;32])>>>;
// A single cancellable preparation. The temp directory owns only the
// latest private output and inspection, never the user's destination.
type Prepared = (tempfile::TempDir, FileRecord, [u8;32]);
type Pending = std::sync::mpsc::Receiver<Prepared>;
pub struct State {
    pub(super) preparing: Option<(Arc<TaskContext>, Pending)>,
    pub(super) preparation: String,
    pub preview_file: Option<PathBuf>,
    pub busy: bool,
    pub preset: &'static str,
    pub container: &'static str,
    pub codec: &'static str,
    pub width: String,
    pub height: String,
    pub fps: String,
    pub match_recording:bool,
    pub aspect: &'static str,
    pub rate_control: &'static str,
    pub bitrate: String,
    pub quality: String,
    pub compression: &'static str,
    pub audio: &'static str,
    pub audio_rate: &'static str,
    pub audio_bitrate: String,
    pub channels: &'static str,
    pub audio_quality: String,
    pub target_size: String,
    pub duration: Option<f64>,
    pub scope: String,
    pub status: String,
    pub error: String,
    pub progress: f32,
    pub writing: bool,
    pub remaining: Option<Duration>,
    pub output: Option<PathBuf>,
    recent: ExportCache,
    pub route: &'static str,
    pub requested: &'static str,
    pub file_step: &'static str,
    // App CPU equivalents, summed resident bytes and device-wide load
    // for NVIDIA, AMD and Apple respectively. None means no reading.
    pub usage: Option<(f32, u64, [Option<u8>; 3])>,
    epoch: u64,
    operation: i64,
    owner: Option<Arc<TaskContext>>,
}
impl Default for State {
    fn default()->Self { Self {
        operation:0,preparing:None,preview_file:None,preparation:String::new(),busy:false,match_recording:true,preset:PRESETS[1],container:"MP4",codec:"H.264",width:"1920".into(),height:"1080".into(),fps:"60".into(),aspect:"16:9",
        rate_control:"Bitrate",bitrate:"16000".into(),quality:"16".into(),compression:"Balanced",audio:"AAC",audio_rate:"48000",audio_bitrate:"256".into(),channels:"Stereo",audio_quality:"10".into(),target_size:"100".into(),duration:None,scope:"Project sequence; selected source when no sequence is authored".into(),status:String::new(),error:String::new(),progress:0.,writing:false,remaining:None,output:None,recent:Default::default(),route:"",requested:"",file_step:"",usage:None,epoch:0,owner:None,
    } }
}
impl State {
    pub fn configuration(&self)->Result<(DeliveryProfile,EncodingOptions),String> {
        let parse=|value:&str,label:&str|value.trim().parse::<u64>().map_err(|_|format!("Enter a valid {label}."));
        let rate=if let Some((n,d))=self.fps.trim().split_once('/') {
            Rate{numerator:u32::try_from(parse(n,"frame-rate numerator")?).ok().and_then(NonZeroU32::new).ok_or("Enter a positive frame-rate numerator.")?,denominator:u32::try_from(parse(d,"frame-rate denominator")?).ok().and_then(NonZeroU32::new).ok_or("Enter a positive frame-rate denominator.")?}
        } else {
            let fps=self.fps.trim().parse::<f64>().map_err(|_|"Enter FPS as a number or rational value such as 30000/1001.")?;
            if !fps.is_finite()||fps<1.||fps>240.{return Err("Choose a frame rate between 1 and 240 FPS.".into());}
            let numerator=(fps*1000.).round() as u32;let(mut a,mut b)=(numerator,1000);while b!=0{(a,b)=(b,a%b);}
            Rate{numerator:NonZeroU32::new(numerator/a).unwrap(),denominator:NonZeroU32::new(1000/a).unwrap()}
        };
        let codec=match self.codec{"H.264"=>"h264","HEVC"=>"hevc","VP9"=>"vp9",_=>return Err("Select a supported video codec.".into())};
        let container=match self.container{"MP4"=>"mp4","MOV"=>"mov","WebM"=>"webm",_=>return Err("Select an output container.".into())};
        let audio=match self.audio{"None"=>None,"AAC"=>Some("aac"),"Opus"=>Some("opus"),"Vorbis"=>Some("vorbis"),"PCM 16-bit"=>Some("pcm_s16le"),"PCM 24-bit"=>Some("pcm_s24le"),"ALAC"=>Some("alac"),_=>return Err("Select a supported audio codec.".into())};
        let profile=DeliveryProfile {container:container.into(),video:Some(VideoProfile{width:u32::try_from(parse(&self.width,"width")?).map_err(|_|"Width is too large.")?,height:u32::try_from(parse(&self.height,"height")?).map_err(|_|"Height is too large.")?,pixel_aspect:Rate{numerator:NonZeroU32::MIN,denominator:NonZeroU32::MIN},fps:rate,codec:codec.into(),color_space:"bt709".into(),alpha_mode:"opaque".into()}),audio_codec:audio.map(str::to_owned),audio_rate:audio.map(|_|self.audio_rate.parse::<u32>().ok().and_then(NonZeroU32::new).ok_or("Select an audio sample rate.")).transpose()?,bitrate:Some(parse(&self.bitrate,"video bitrate in kbps")?.checked_mul(1000).ok_or("Video bitrate is too large.")?)};
        let target=self.target_size.trim().parse::<f64>().ok().filter(|v|v.is_finite()&&*v>0.).map(|v|(v*1024.*1024.) as u64);
        let options=EncodingOptions {rate_control:if self.rate_control=="Advanced CRF" {"Quality"} else {self.rate_control}.into(),quality:u8::try_from(parse(&self.quality,"quality (0–51)")?).map_err(|_|"Quality must be between 0 and 51.")?,compression:match self.compression{"Fast"=>"veryfast","Balanced"=>"medium","Smallest"=>"slow",_=>return Err("Select a compression level.".into())}.into(),audio_bitrate:parse(&self.audio_bitrate,"audio bitrate in kbps")?.checked_mul(1000).ok_or("Audio bitrate is too large.")?,channels:if self.channels=="Mono"{1}else{2},audio_quality:u8::try_from(parse(&self.audio_quality,"Opus complexity (0–10)")?).map_err(|_|"Audio complexity must be 0–10.")?,target_bytes:target,project_digest:[0;32]};
        options.validate(&profile)?;
        if let Some((a,b))=self.aspect.split_once(':') && let Some(video)=&profile.video{
            let (a,b)=(parse(a,"aspect")?,parse(b,"aspect")?);
            if (u64::from(video.width)*b).abs_diff(u64::from(video.height)*a)>=2*a{
                return Err("The dimensions do not match the selected aspect. Change the size or choose Custom.".into());
            }
        }
        if let Some(duration)=self.duration{options.video_bitrate(&profile,duration)?;}
        Ok((profile,options))
    }
    pub fn size_estimate(&self, config:&Result<(DeliveryProfile,EncodingOptions),String>)->String {
        let Ok((profile,options))=config else{return "Correct the settings to calculate an estimate.".into()};
        let Some(seconds)=self.duration else{return "Size estimate needs a known project duration.".into()};
        if options.rate_control=="Quality"{
            return "Quality mode · exact bytes available after preparation.".into();
        }
        let Ok(video)=options.video_bitrate(profile,seconds)else{return "The target size is too small for these settings.".into()};
        let audio=options.audio_bitrate(profile);
        let bytes=(video.saturating_add(audio) as f64*seconds/8.*1.03).ceil();
        format!("Estimated {:.1} MiB · {bytes:.0} bytes · actual size may vary",bytes/1048576.)
    }
}

impl Editor {
    pub fn export_action(&mut self,message:Msg)->Task<Message>{
        // Only log reviewed messages. Worker errors can contain private file paths.
        let failure_reason = |message: &str| match message {
            INVALID_TIMING => INVALID_TIMING,
            INVALID_SNAPSHOT => INVALID_SNAPSHOT,
            SNAPSHOT_STORAGE => SNAPSHOT_STORAGE,
            "Invalid source clock." => "A source has invalid timing metadata.",
            "The project changed before export. Retry from its current revision." => "Project revision changed before export.",
            "The timeline changed or contains edits this renderer cannot preserve." => "Timeline changed or contains unsupported edits.",
            "No temporary storage." => "Temporary export storage is unavailable.",
            "Export cancelled." => "Export cancelled.",
            error if error.contains("preflight failed") => {
                if error.contains("BT.709") {
                    "Export preflight failed. The encoder did not preserve BT.709 color metadata."
                } else if error.contains("audio codec, rate and channel layout") {
                    "Export preflight failed. Check the audio codec, rate and channel layout."
                } else {
                    "Export preflight failed. Check the container and video format in Export."
                }
            }
            _ => "Export stopped. See the Export panel for details.",
        };
        let changed = !self.export.busy && matches!(message, Msg::Open | Msg::Preset(_) | Msg::Select(..) | Msg::Text(..) | Msg::MatchRecording(_));
        if changed {
            if let Some((owner,pending)) = self.export.preparing.take() {
                owner.cancelled.store(true,Ordering::Release);
                // The receiver may own a multi-GB TempDir. Unlink it off the UI thread.
                tokio::task::spawn_blocking(move || drop(pending));
            }
            self.export.preview_file=None;
            self.export.preparation.clear();
            self.export.route="";
            self.export.file_step = "";
            self.export.epoch = self.export.epoch.wrapping_add(1);
        }
        // Reject stale inspector events before allocating an export job or
        // presenting a native chooser. Record only produces a project asset.
        if matches!(message, Msg::Start) {
            if self.busy || self.panel != crate::Panel::Export || self.recorder.check.is_some()
                || self.recorder.challenge.is_some() || self.perf.open || self.closing {
                return Task::none();
            }
            let sequence = self.session.sequence_seconds.is_some_and(|s| s.is_finite() && s > 0.);
            let source = self.session.selected.and_then(|i| self.session.items.get(i))
                .is_some_and(|asset| asset.inspected && asset.unavailable.is_none()
                    && asset.identity.is_some_and(|(_, bytes)| bytes > 0));
            if !sequence && !source {
                self.export.error = "Select available media or record a take before exporting.".into();
                return Task::none();
            }
        }
        // Log phase changes only. Frame callbacks share the worker's operation
        // and can arrive after an inspector change has superseded that job.
        match &message {
            Msg::Progress(epoch, done, _, _, route)
                if *epoch == self.export.epoch && self.export.route != *route
                    && (self.export.preparing.is_some() || (self.export.busy
                        && (!self.export.writing || *done == 0)
                        && (*route != "Prepared timeline" || self.export.route.is_empty()))) =>
            {
                diagnostic!(self.diagnostics, 7, 1, "Export", "Editor::export_action",
                    "EXPORT_ROUTE", self.export.operation, *route);
                self.export.route = route;
            }
            Msg::Writing(epoch, _, detail, _, _)
                if *epoch == self.export.epoch && self.export.file_step != *detail
                    && (self.export.busy || self.export.preparing.is_some()) =>
            {
                diagnostic!(self.diagnostics, 7, 1, "Export", "Editor::export_action",
                    "EXPORT_PHASE", self.export.operation, *detail);
                self.export.file_step = detail;
            }
            _ => {}
        }
        match message {
            Msg::Open => {
                if self.export.busy { return Task::none(); }
                self.export.error.clear();
                // Resolve saved choices only through the editor's supported values.
                let book=&self.session.layouts_v1;
                let s=&mut self.export;
                if let Some(saved)=&book.delivery {
                    let value=|name:&str|saved.fields.get(name).map(String::as_str);
                    let choice=|name:&str,options:&[&'static str]|options.iter().copied().find(|v|Some(*v)==value(name));
                    s.preset=choice("preset",&PRESETS).unwrap_or(PRESETS[5]);
                    s.match_recording=saved.match_recording;
                    s.container=choice("container",&["MP4","MOV","WebM"]).unwrap_or("MP4");
                    s.codec=choice("codec",&["H.264","HEVC","VP9"]).unwrap_or("H.264");
                    s.aspect=choice("aspect",&["16:9","9:16","1:1","4:5","4:3","Custom"]).unwrap_or("Custom");
                    s.rate_control=choice("rate_control",&["Quality","Advanced CRF","Bitrate","Target size"]).unwrap_or("Bitrate");
                    s.compression=choice("compression",&["Fast","Balanced","Smallest"]).unwrap_or("Balanced");
                    s.channels=choice("channels",&["Mono","Stereo"]).unwrap_or("Stereo");
                    s.audio=choice("audio",&["AAC","Opus","Vorbis","ALAC","PCM 16-bit","PCM 24-bit","None"]).unwrap_or("AAC");
                    s.audio_rate=choice("audio_rate",&["8000","16000","22050","24000","32000","44100","48000","88200","96000"]).unwrap_or("48000");
                    s.width=value("width").unwrap_or_default().to_owned();
                    s.height=value("height").unwrap_or_default().to_owned();
                    s.fps=value("fps").unwrap_or_default().to_owned();
                    s.bitrate=value("bitrate").unwrap_or_default().to_owned();
                    s.quality=value("quality").unwrap_or_default().to_owned();
                    s.audio_bitrate=value("audio_bitrate").unwrap_or_default().to_owned();
                    s.audio_quality=value("audio_quality").unwrap_or_default().to_owned();
                    s.target_size=value("target_size").unwrap_or_default().to_owned();
                }else if book.size[1]>0 {
                    // An unconfigured layout starts from defaults, not the last
                    // destination's codec, frame rate or target size.
                    *s=State{epoch:s.epoch,recent:s.recent.clone(),output:s.output.take(),..State::default()};
                    s.width=book.size[0].to_string();s.height=book.size[1].to_string();
                    s.preset=PRESETS[5];s.aspect="Custom";
                }
                // CC-51 / CC-213. A panel visit reads only committed session
                // metadata. Start still validates the frozen project on disk.
                if let Some(seconds) = self.session.sequence_seconds {
                    self.export.duration = Some(seconds);
                    self.export.scope = "Project timeline".into();
                } else if let Some(source) = self.session.selected.and_then(|i| self.session.items.get(i)) {
                    self.export.duration = Some(if source.duration_ms == 0 {
                        5.
                    } else { source.duration_ms as f64 / 1000. });
                    self.export.scope = "Selected source with timeline edits".into();
                } else {
                    self.export.duration = None;
                    self.export.scope.clear();
                    self.export.error = "Select a source or author a sequence before exporting.".into();
                }
            }
            Msg::MatchRecording(enabled) if !self.export.busy=>self.export.match_recording=enabled,
            Msg::Preset(name) if !self.export.busy=>{
                if name!=PRESETS[5]{
                    self.export.container="MP4";self.export.codec="H.264";self.export.fps="60".into();
                    self.export.audio="AAC";self.export.audio_rate="48000";self.export.audio_bitrate=if name==PRESETS[0] || name==PRESETS[1] {"256"} else {"192"}.into();
                    self.export.channels="Stereo";self.export.audio_quality="10".into();self.export.compression="Balanced";self.export.rate_control="Bitrate";
                }
                self.export.preset=name;
                match name{
                    "Source dimensions"|"YouTube · Landscape"|"Shorts / Reels · Vertical"|"LinkedIn · Feed"|"Square"|"Classic · 4:3"|"Lightweight chat"=>{
                        let source=self.session.splices.iter().flat_map(|v|v.iter()).filter(|p|p.lanes&1!=0)
                            .find_map(|p|self.session.source_index.get(&p.source).and_then(|&i|self.session.items.get(i)))
                            .or_else(||self.session.selected.and_then(|i|self.session.items.get(i)));
                        let (w,h,aspect,bitrate)=match name {
                            "Source dimensions"=>if let Some(a)=source.filter(|a|a.width>0 && a.height>0){
                                (a.width,a.height,"Custom","12000")
                            }else{self.export.error="Choose a video or image first.".into();return Task::none();},
                            "YouTube · Landscape"=>(1920,1080,"16:9","12000"),
                            "Shorts / Reels · Vertical"=>(1080,1920,"9:16","10000"),
                            "LinkedIn · Feed"=>(1080,1350,"4:5","8000"),
                            "Square"=>(1080,1080,"1:1","6000"),
                            "Classic · 4:3"=>(1440,1080,"4:3","8000"),
                            _=>(854,480,"Custom","1200")
                        };
                        let s=&mut self.export;
                        s.width=w.to_string();s.height=h.to_string();s.aspect=aspect;
                        s.fps="30".into();s.rate_control="Bitrate";s.bitrate=bitrate.into();s.quality="20".into();
                        if name=="Lightweight chat"{s.audio_bitrate="96".into();}
                        if matches!(name,"Source dimensions"|"YouTube · Landscape")
                            && let Some(stream)=source.and_then(|a|a.streams.iter().find(|v|v.kind=="video" && v.frame_rate_den>0 && v.frame_rate_num>0)){
                            s.fps=format!("{}/{}",stream.frame_rate_num,stream.frame_rate_den);
                        }
                    }
                    "Maximum Quality (4K)"=>{
                        self.export.width="3840".into();self.export.height="2160".into();
                        self.export.quality="16".into();self.export.bitrate="45000".into();
                        // CC-214. CPU-only delivery prioritizes throughput at
                        // the same quality target. Keep the effort editable.
                        self.export.compression=if self.perf.config.as_ref()
                            .is_some_and(|c| c.settings.mode == creator_resources::Mode::Cpu)
                        { "Fast" } else { "Smallest" };
                        self.export.aspect="16:9";
                    },
                    "High Quality (1080p)"=>{self.export.width="1920".into();self.export.height="1080".into();self.export.quality="16".into();self.export.bitrate="16000".into();self.export.compression="Balanced";self.export.aspect="16:9";},
                    "Web Optimized"=>{self.export.width="1920".into();self.export.height="1080".into();self.export.fps="30".into();self.export.quality="23".into();self.export.bitrate="8000".into();self.export.compression="Balanced";self.export.rate_control="Bitrate";self.export.aspect="16:9";},
                    "Social Media Optimized"=>{self.export.width="1080".into();self.export.height="1920".into();self.export.fps="30".into();self.export.quality="21".into();self.export.bitrate="10000".into();self.export.aspect="9:16";},
                    "Small File Size"=>{self.export.width="1280".into();self.export.height="720".into();self.export.fps="30".into();self.export.quality="28".into();self.export.bitrate="2500".into();self.export.compression="Smallest";self.export.rate_control="Bitrate";self.export.aspect="16:9";},_=>()}
            }
            Msg::Select(field,value) if !self.export.busy=>{
                self.export.preset=PRESETS[5];self.export.error.clear();
                match field{
                    "container"=>{self.export.container=value;match value{"WebM"=>{self.export.codec="VP9";self.export.audio="Opus";self.export.audio_rate="48000";},"MOV"|"MP4"=>{self.export.codec="H.264";self.export.audio="AAC";},_=>()}},
                    "codec"=>self.export.codec=value,"rate"=>{
                        if value=="Quality" {self.export.quality="16".into();}
                        self.export.rate_control=value;
                    },"compression"=>self.export.compression=value,"audio"=>self.export.audio=value,"sample"=>self.export.audio_rate=value,"channels"=>self.export.channels=value,
                    "resolution"=>{self.export.aspect="16:9";match value{"4K UHD"=>{self.export.width="3840".into();self.export.height="2160".into();},"1440p"=>{self.export.width="2560".into();self.export.height="1440".into();},"1080p"=>{self.export.width="1920".into();self.export.height="1080".into();},"720p"=>{self.export.width="1280".into();self.export.height="720".into();},_=>()}
                    },
                    "aspect"=>{self.export.aspect=value;if let Some((n,d))=value.split_once(':').and_then(|(n,d)|Some((n.parse::<u32>().ok()?,d.parse::<u32>().ok()?))){if let Ok(width)=self.export.width.parse::<u32>(){self.export.height=((u64::from(width)*u64::from(d)/u64::from(n)/2)*2).max(16).to_string();}}},_=>()}
            }
            Msg::Text(field,value) if !self.export.busy=>{
                if value.len()>32{return Task::none();}self.export.preset=PRESETS[5];self.export.error.clear();
                match field{"width"=>{self.export.width=value;self.export.aspect="Custom";},"height"=>{self.export.height=value;self.export.aspect="Custom";},"fps"=>self.export.fps=value,"bitrate"=>self.export.bitrate=value,"quality"=>self.export.quality=value,"audio_bitrate"=>self.export.audio_bitrate=value,"audio_quality"=>self.export.audio_quality=value,"target"=>self.export.target_size=value,_=>()}
            }
            Msg::Start if !self.export.busy=>{
                // Playback and analysis use independent grants. Freeze this revision
                // and verify it again on disk in the delivery worker.
                let (profile,options)=match self.export.configuration(){Ok(config)=>config,Err(error)=>{self.export.error=error;return Task::none();}};
                let session=self.session.clone();let original_owner=session.project;
                let preparation = self.export.preparing.take();
                self.export.preview_file=None;
                self.export.preparation.clear();
                if preparation.is_none() {self.export.epoch=self.export.epoch.wrapping_add(1);}
                let epoch=self.export.epoch;
                let project=session.project.map_or(u128::from(epoch)+1,|owner|owner.0);
                let revision=session.project.map_or(0,|owner|owner.1);
                let (owner, pending) = if let Some((owner,rx)) = preparation {
                    (owner,Some(rx))
                } else {
                    (Arc::new(TaskContext{project:Some(project),revision:Some(revision),job:Some(u128::from(epoch)+1),..Default::default()}),None)
                };
                self.export.owner=Some(owner.clone());self.export.busy=true;self.export.error.clear();self.export.output=None;self.export.progress=0.;self.export.remaining=None;self.export.status="Preparing export…".into();
                let settings=self.perf.config.as_ref().map(|config|config.settings).unwrap_or_default();
                let name=session.document.as_ref().or(session.file.as_ref()).and_then(|p|p.file_stem()).and_then(|s|s.to_str()).unwrap_or("Untitled project");
                let filename=format!("{name}.{}",profile.container);
                // CC-51 / CC-213. The native save chooser belongs to the
                // editor, including when its window occupies the full screen.
                let mode=if self.export.rate_control=="Advanced CRF" {
                    creator_resources::Mode::Cpu
                } else {self.perf.config.as_ref().map(|c|c.settings.mode).unwrap_or_default()};
                let high_quality=self.export.preset==PRESETS[0] || self.export.preset==PRESETS[1];
                if pending.is_none() {self.export.route="";}
                self.export.usage = None;
                self.export.file_step = "";
                self.export.requested = match mode {
                    creator_resources::Mode::Cpu => "CPU only",
                    creator_resources::Mode::Auto => "Automatic",
                    creator_resources::Mode::Accelerated => "Prefer device",
                };
                if pending.is_none() {
                    self.export.operation = chrono::Utc::now().timestamp_micros();
                }
                diagnostic!(self.diagnostics, 7, 1, "Export", "Editor::export_action", "EXPORT_STARTED",
                    self.export.operation, format!("Export requested · {} · {}", self.export.preset, self.export.requested));
                self.export.writing=false;
                let match_recording=self.export.preset==PRESETS[1] && self.export.match_recording
                    && session.sequence_seconds.is_none() && session.selected.and_then(|i|session.items.get(i))
                        .is_some_and(|a|a.name()=="Recording.mp4" && (a.width,a.height)==(1920,1080));
                let recent=self.export.recent.clone();
                let mut request=Some((session,profile,options,owner,settings,filename,recent,pending));
                return iced::window::get_oldest().then(|id|match id{
                    Some(id)=>iced::window::run_with_handles(id,|handles|rfd::AsyncFileDialog::new().set_parent(&handles)).map(Ok),
                    None=>Task::done(Err("The application window is unavailable. Retry export.".to_owned())),
                }).then(move|dialog|{
                    let Some((session,profile,options,owner,settings,filename,recent,pending))=request.take() else{return Task::none();};
                    let dialog=match dialog{Ok(dialog)=>dialog,Err(error)=>return Task::done(Message::Export(Msg::Finished(epoch,original_owner,Err(error))))};
                    Task::stream(iced::stream::channel(8,move|mut output|async move{
                    use iced::futures::SinkExt;
                    let selected=dialog.set_title("Export video").set_file_name(filename)
                        .add_filter("Video",&[profile.container.as_str()]).save_file().await;
                    // CC-213. The App Sandbox save panel can grant just one
                    // filename. Atomic staging and verified credit sidecars
                    // require its containing directory as well.
                    #[cfg(target_os="macos")]
                    let file_access = selected.as_ref().and_then(|file| creator_resources::file_access::picked(file.path(), false));
                    #[cfg(target_os="macos")]
                    let mut folder_access = None;
                    #[cfg(target_os="macos")]
                    let selected=if let Some(file)=selected {
                        let parent=file.path().parent().map(PathBuf::from);
                        let folder=parent.clone();
                        let denied=tokio::task::spawn_blocking(move||folder.is_some_and(|dir|
                            tempfile::Builder::new().prefix(".ccpro-export-").tempdir_in(dir)
                                .is_err_and(|e|e.kind()==std::io::ErrorKind::PermissionDenied)
                        )).await.unwrap_or(false);
                        if denied && let Some(parent)=parent {
                            let grant=rfd::AsyncFileDialog::new().set_directory(&parent)
                                .set_title("Select the same export folder to allow temporary files and credits")
                                .pick_folder().await;
                            folder_access = grant.as_ref().and_then(|g| creator_resources::file_access::picked(g.path(), true));
                            if grant.is_some_and(|g|g.path()==parent) {Some(file)}else{None}
                        }else{Some(file)}
                    }else{None};
                    let result=if let Some(selected)=selected{
                        // CC-213.04. One low-rate sampler independent of frame
                        // delivery. Dropping its sender wakes it even on early exit.
                        let (_stop, stopped) = std::sync::mpsc::sync_channel::<()>(0);
                        let mut stats = output.clone();
                        let monitor_gpu = mode != creator_resources::Mode::Cpu && profile.video.as_ref().is_some_and(|v| v.codec != "vp9");
                        tokio::task::spawn_blocking(move || {
                            use sysinfo::{ProcessRefreshKind, ProcessesToUpdate};
                            let Ok(mut system) = sysinfo::System::new() else { return };
                            let root = sysinfo::Pid::from_u32(std::process::id());
                            let refresh = ProcessRefreshKind::nothing().without_tasks().with_cpu().with_memory();
                            let mut gpus = monitor_gpu.then(|| sysinfo::Gpus::new().ok()).flatten();
                            let mut primed = false;
                            loop {
                                system.refresh_processes_specifics(ProcessesToUpdate::All, true, refresh);
                                if let Some(devices) = &mut gpus {
                                    devices.refresh(true);
                                }
                                if primed && let Some(editor) = system.process(root) {
                                    let mut cores = editor.cpu_usage() / 100.;
                                    let mut bytes = editor.memory();
                                    for process in system.processes().values() {
                                        // Include media workers and their codec children.
                                        if let Some(parent) = process.parent()
                                            && (parent == root || system.process(parent).and_then(|p| p.parent()) == Some(root))
                                        {
                                            cores += process.cpu_usage() / 100.;
                                            bytes = bytes.saturating_add(process.memory());
                                        }
                                    }
                                    let mut load = [None; 3];
                                    let mut seen = [false; 3];
                                    for gpu in gpus.iter().flat_map(|devices| devices.iter()) {
                                        let vendor = gpu.vendor().unwrap_or_default().to_ascii_lowercase();
                                        let index = if vendor.contains("nvidia") { 0 }
                                            else if vendor.contains("amd") || vendor.contains("advanced micro") { 1 }
                                            else if cfg!(target_os="macos") { 2 }
                                            else { continue };
                                        // Without an adapter ID, multiple devices of
                                        // one brand cannot be safely attributed.
                                        load[index] = gpu.usage().filter(|n| !seen[index] && n.is_finite())
                                            .map(|n| n.round().clamp(0.,100.) as u8);
                                        seen[index] = true;
                                    }
                                    if bytes > 0 && cores.is_finite() {
                                        let _ = stats.try_send(Message::Export(Msg::Usage(epoch, cores, bytes, load)));
                                    }
                                }
                                primed = true;
                                if !matches!(stopped.recv_timeout(Duration::from_millis(800)), Err(std::sync::mpsc::RecvTimeoutError::Timeout)) {
                                    break;
                                }
                            }
                        });
                        let final_steps = std::sync::Mutex::new(output.clone());
                        let progress=std::sync::Mutex::new(output.clone());
                        tokio::task::spawn_blocking(move||{
                            #[cfg(target_os="macos")]
                            let _output_access = (file_access, folder_access);
                            run_export(&owner,session,profile,options,settings,selected.path().to_owned(),mode,high_quality,match_recording,recent,pending,false,&|done,total,elapsed,route|{
                                if let Ok(mut sender)=progress.try_lock(){let _=sender.try_send(Message::Export(Msg::Progress(epoch,done,total,elapsed,route)));}
                            }, &|step, detail, done, total| {
                                let update = Message::Export(Msg::Writing(epoch, step, detail, done, total));
                                if let Ok(mut sender) = final_steps.lock() {
                                    if total == 0 && !detail.starts_with("Export queued") {
                                        // Reserve a slot for each phase change. Repeated
                                        // capacity notices share the bounded progress lane.
                                        let _ = sender.clone().try_send(update);
                                    } else {
                                        let _ = sender.try_send(update);
                                    }
                                }
                            }).map(|(record,_,credited,_)|Some((record.path,credited)))
                        }).await.unwrap_or_else(|_|Err("The export worker stopped. The previous destination was kept.".into()))
                    }else{owner.cancelled.store(true, Ordering::Release);Ok(None)};
                    let _=output.send(Message::Export(Msg::Finished(epoch,original_owner,result))).await;
                    }))
                });
            }
            Msg::Usage(epoch, cores, bytes, load) if epoch == self.export.epoch && self.export.busy => {
                self.export.usage = Some((cores, bytes, load));
            }
            Msg::Prepared(epoch, label, path) if epoch==self.export.epoch && self.export.preparing.is_some() => {
                if path.is_some() {
                    diagnostic!(self.diagnostics, 7, 1, "Export", "Editor::export_action", "EXPORT_PREPARED",
                        self.export.operation, label.lines().next().unwrap_or("Export preview ready."));
                } else {
                    diagnostic!(self.diagnostics, 7, 3, "Export", "Editor::export_action", "EXPORT_PREPARATION_FAILED",
                        self.export.operation, failure_reason(&label));
                }
                self.export.preview_file=path;
                self.export.preparation=label;
            }
            Msg::Progress(epoch,done,total,elapsed,_) if epoch==self.export.epoch && self.export.preparing.is_some() => {
                let eta=if done>0 && total>done && elapsed.as_secs_f64()>0. {
                    format!(" · ~{:.0}s of video processing left",elapsed.as_secs_f64()*(total-done) as f64/done as f64)
                }else{" · estimating".to_owned()};
                self.export.preparation=format!("Preparing preview · {}%{eta}",done.saturating_mul(100)/total.max(1));
            }
            Msg::Writing(epoch,_,detail,_,_) if epoch==self.export.epoch && self.export.preparing.is_some() => {
                self.export.preparation = detail.split(" · ").next().unwrap_or(detail).into();
            }
            Msg::Cancel=>{if let Some(owner)=&self.export.owner{owner.cancelled.store(true,Ordering::Release);self.export.status="Cancelling export…".into();}}
            Msg::Writing(epoch, step, detail, done, total) if epoch == self.export.epoch && self.export.busy => {
                self.export.writing = !detail.starts_with("Export queued") && detail != "Resuming export";
                self.export.remaining = None;
                self.export.progress = (step as f32 + done.min(total) as f32 / total.max(1) as f32) / 7.;
                if !self.export.owner.as_ref().is_some_and(|owner| owner.cancelled.load(Ordering::Acquire)) {
                    self.export.status = if total > 0 {
                        format!("Checked {done} of {total} frames")
                    } else {
                        if detail == "Retrying the full check on CPU" {
                            "Rechecking the video…".into()
                        } else {
                            format!("{detail}…")
                        }
                    };
                }
            }
            Msg::Progress(epoch,done,total,elapsed,_) if epoch==self.export.epoch&&self.export.busy&&(!self.export.writing||done==0)=>{
                self.export.writing=false;
                self.export.progress=done as f32/total.max(1)as f32;
                if !self.export.owner.as_ref().is_some_and(|owner| owner.cancelled.load(Ordering::Acquire)) {
                    self.export.status = if done >= total {
                        "Checking video and audio…".into()
                    } else if total <= 1 {
                        "Preparing video…".into()
                    } else {
                        if done >= 8 && !elapsed.is_zero() {
                            format!("Frame {done} of {total} · {:.1} fps", done as f64 / elapsed.as_secs_f64())
                        } else {
                            format!("Frame {done} of {total}")
                        }
                    };
                }
                self.export.remaining=(done>=8&&done<total).then(||Duration::try_from_secs_f64(elapsed.as_secs_f64()/done as f64*(total-done)as f64).ok()).flatten();
            }
            Msg::Finished(epoch,owner,result) if epoch==self.export.epoch=>{
                let (level, code, detail) = match &result {
                    Ok(Some(_)) => (1, "EXPORT_VERIFIED", "Export complete. Output verified."),
                    Ok(None) => (1, "EXPORT_CANCELLED", "Export cancelled."),
                    Err(error) => (3, "EXPORT_FAILED", failure_reason(error)),
                };
                diagnostic!(self.diagnostics, 7, level, "Export", "Editor::export_action", code, self.export.operation, detail);
                self.export.busy=false;self.export.writing=false;self.export.owner=None;self.export.remaining=None;
                match result {
                    Ok(Some((path, credited))) => {
                        self.export.progress = 1.;
                        self.export.status = if owner == self.session.project {
                            "Export complete · Verified".into()
                        } else {
                            "Export complete for the previously selected project revision. The output passed independent decoding checks.".into()
                        };
                        if credited {
                            self.export.status.push_str(" · Asset credits saved alongside the video");
                        }
                        self.export.output = Some(path);
                    }
                    Ok(None) => self.export.status = "Export cancelled.".into(),
                    Err(error) => {
                        self.export.status = "Export not completed.".into();
                        self.export.error = error;
                    }
                }
            }
            Msg::OpenOutput(_) | Msg::PlayConversion=>{
                let folder=matches!(message,Msg::OpenOutput(true));
                let file=if matches!(message,Msg::PlayConversion) {
                    if self.export.preparing.is_none() || self.export.busy || self.panel!=crate::Panel::Export{return Task::none();}
                    self.export.preview_file.clone()
                }else{self.export.output.clone()};
                if let Some(path)=file{return Task::perform(async move{tokio::task::spawn_blocking(move||{
                    let path=if folder{path.parent().ok_or("The output folder is unavailable.")?.to_owned()}else{path};
                    #[cfg(target_os="linux")]let mut command=std::process::Command::new("/usr/bin/xdg-open");
                    #[cfg(target_os="macos")]let mut command=std::process::Command::new("/usr/bin/open");
                    #[cfg(target_os="windows")]let mut command=std::process::Command::new(std::env::var_os("SystemRoot").map(PathBuf::from).ok_or("Windows system directory is unavailable.")?.join("explorer.exe"));
                    command.arg(path).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().map_err(|_|"The operating system could not open this output.".to_owned())?;Ok(())
                }).await.unwrap_or_else(|_|Err("The output launcher stopped.".into()))},|result|Message::Export(Msg::Opened(result)));}
            }
            Msg::Opened(result)=>if let Err(error)=result{self.export.error=error;},
            _=>(),
        }
        // CC-213/214. Debounce edits and speculate only for an idle, committed
        // sequence. Transfer the running worker to Start instead of racing it.
        if changed
            && self.panel == crate::Panel::Export
            && !self.busy
            && !self.viewer.playing
            && !self.perf.open
            && self.recorder.commands.is_none()
            && (self.session.splices.is_some() || self.session.selected.is_some())
            && let Some(config) = &self.perf.config
            && let Ok((profile, options)) = self.export.configuration()
            && self.export.duration.is_some_and(|d| d > 0.)
        {
            let settings = config.settings;
            let mode = if self.export.rate_control == "Advanced CRF" {
                creator_resources::Mode::Cpu
            } else {
                config.settings.mode
            };
            let high_quality = self.export.preset == PRESETS[0] || self.export.preset == PRESETS[1];
            let epoch = self.export.epoch;
            let (project,revision)=self.session.project.unwrap_or((u128::from(epoch)+1,0));
            let owner = Arc::new(TaskContext {
                project: Some(project),
                revision: Some(revision),
                job: Some(u128::from(epoch) + 1),
                ..Default::default()
            });
            let (tx, rx) = std::sync::mpsc::sync_channel(1);
            self.export.operation = chrono::Utc::now().timestamp_micros();
            diagnostic!(self.diagnostics, 7, 1, "Export", "Editor::export_action", "EXPORT_PREPARING",
                self.export.operation, format!("Preparing export · {}", self.export.preset));
            self.export.preparing = Some((owner.clone(), rx));
            let recent = self.export.recent.clone();
            let session = self.session.clone();
            let match_recording=self.export.preset==PRESETS[1] && self.export.match_recording
                && session.sequence_seconds.is_none() && session.selected.and_then(|i|session.items.get(i))
                    .is_some_and(|a|a.name()=="Recording.mp4" && (a.width,a.height)==(1920,1080));
            return Task::stream(iced::stream::channel(4, move |mut stream| async move {
                use iced::futures::SinkExt;
                tokio::time::sleep(Duration::from_millis(700)).await;
                if owner.cancelled.load(Ordering::Acquire) {
                    return;
                }
                let updates = std::sync::Mutex::new(stream.clone());
                let needs_local_storage = cfg!(target_os = "linux") || !session.scene_placements.is_empty();
                let result = tokio::task::spawn_blocking(move || -> Result<(PathBuf,String), String> {
                    // CC-32 / CC-156. Every export freezes a project database.
                    // The OS temp volume can be a RAM disk where CC-32
                    // cannot guarantee local journal semantics.
                    let dir = if needs_local_storage {
                        let settings = creator_resources::Settings::path()?;
                        let mut stage = tempfile::Builder::new();
                        stage.prefix(".scene-delivery-");
                        #[cfg(unix)]
                        {
                            use std::os::unix::fs::PermissionsExt;
                            stage.permissions(std::fs::Permissions::from_mode(0o700));
                        }
                        stage.tempdir_in(settings.parent().ok_or("No export staging folder.")?)
                    } else {
                        tempfile::tempdir()
                    }.map_err(|_| "No temporary storage.")?;
                    let dest = dir.path().join(format!("prepared.{}", profile.container));
                    let started=std::time::Instant::now();
                    let (record, key, _, review) = run_export(
                        &owner,
                        session,
                        profile,
                        options,
                        settings,
                        dest,
                        mode,
                        high_quality,
                        match_recording,
                        recent,
                        None,
                        true,
                        &|done, total, time, route| {
                            if let Ok(mut sender) = updates.try_lock() {
                                let _ = sender
                                    .try_send(Message::Export(Msg::Progress(epoch, done, total, time, route)));
                            }
                        },
                        &|step, detail, done, total| {
                            if let Ok(mut sender) = updates.try_lock() {
                                let _ = sender
                                    .try_send(Message::Export(Msg::Writing(epoch, step, detail, done, total)));
                            }
                        },
                    )?;
                    let file=record.path.clone();
                    let summary=format!("{} bytes · {:.1}s to prepare{}{}",record.bytes,started.elapsed().as_secs_f64(),
                        if review.is_empty(){""}else{"\n"},review.join("\n"));
                    tx.send((dir, record, key)).map_err(|_| "Discarded preparation.".to_owned())?;
                    Ok((file,summary))
                })
                .await;
                // CC-156. Surface stale animation receipts before the user
                // chooses a destination. Ignore obsolete jobs by epoch.
                let (label,path)=match result {
                    Ok(Ok((path,details)))=>(details,Some(path)),
                    Ok(Err(reason))=>(reason,None),
                    Err(_)=>("Preview preparation stopped.".into(),None),
                };
                let _ = stream
                    .send(Message::Export(Msg::Prepared(epoch, label, path)))
                    .await;
            }));
        }
        Task::none()
    }
}

const INVALID_TIMING: &str = "Cannot prepare export. The project failed media or timeline validation (CC-30).";
const INVALID_SNAPSHOT: &str = "Cannot prepare export. The project snapshot failed validation (CC-32).";
const SNAPSHOT_STORAGE: &str = "Cannot save the temporary export snapshot. Check local storage and write access.";

/// CC-213 / CC-214 / CC-216 / CC-221. Hold the complete session workspace
/// through encoding, validate authorized bytes, and publish only a verified output.
fn run_export(ctx:&TaskContext,session:Session,mut profile:DeliveryProfile,mut options:EncodingOptions,settings:creator_resources::Settings,mut destination:PathBuf,mode:creator_resources::Mode,high_quality:bool,match_recording:bool,recent:ExportCache,pending:Option<Pending>,preparing:bool,progress:&(dyn Fn(u64,u64,Duration,&'static str)+Sync),writing:&(dyn Fn(u64,&'static str,u64,u64)+Sync))->Result<(FileRecord,[u8;32],bool,Vec<String>),String>{
    use sha2::{Digest as _,Sha256};use std::{fs::File,io::{Read,Seek},sync::Mutex};
    let check=||if ctx.cancelled.load(Ordering::Acquire){Err("Export cancelled.".to_owned())}else{Ok(())};
    check()?;
    if destination.extension().is_none(){destination.set_extension(&profile.container);}
    if !destination.extension().is_some_and(|ext|ext.eq_ignore_ascii_case(&profile.container)){return Err("The output filename extension must match the selected container.".into());}
    let parent=destination.parent().filter(|p|!p.as_os_str().is_empty()).unwrap_or(std::path::Path::new(".")).canonicalize().map_err(|_|"Cannot access the export folder.")?;
    destination=parent.join(destination.file_name().ok_or("Choose an output filename.")?);
    let target_identity=destination.canonicalize().unwrap_or_else(|_|destination.clone());
    for path in session.document.iter().chain(session.file.iter()).chain(session.items.iter().map(|asset|&asset.path)).chain(session.approved.keys()) {
        if path.canonicalize().unwrap_or_else(|_|path.to_owned())==target_identity {
            return Err("Choose an output filename different from the project document, working store and imported originals.".into());
        }
    }
    if session.workspace.is_some()&&session.file.as_ref().and_then(|file|file.parent()).and_then(|folder|folder.canonicalize().ok()).is_some_and(|workspace|target_identity.starts_with(workspace)) {
        return Err("Export outside the application's private project workspace.".into());
    }
    let mut snapshot=if let (Some(path),Some((project,revision)))=(&session.file,session.project){
        let owner=TaskContext{project:Some(project),revision:Some(revision),..Default::default()};
        creator_storage::cc_032::save_transactional_snapshot(&owner,ProjectCommand::Open,path).map_err(|_|"The project changed before export. Retry from its current revision.")?.project
    }else{ProjectSnapshot{project_id:ctx.project.unwrap().to_string(),revision:Revision(0),settings:ProjectSettings{intent:Default::default(),timeline_rate:profile.video.as_ref().unwrap().fps,audio_rate:NonZeroU32::new(48_000).unwrap(),layouts:vec![]},media:vec![],clips:vec![],attachments:vec![],maps:vec![],graphics:vec![],audio:vec![],dependencies:vec![],dependency_versions:vec![]}};
    let selected=session.selected.and_then(|i|session.items.get(i));
    if session.implicit && snapshot.settings.intent.splices.is_none()
        && session.project.is_some_and(|(_,rev)| snapshot.revision.0 == rev)
        && snapshot.clips.is_empty() && snapshot.audio.is_empty() && snapshot.graphics.is_empty()
        && snapshot.maps.is_empty() && snapshot.attachments.is_empty() && snapshot.settings.layouts.is_empty()
    {
        snapshot.settings.intent.splices = session.splices.as_deref().cloned();
    }
    // CC-31. A clean export may leave unburned captions in the project.
    // Never silently publish a composition missing a legacy visual title.
    if snapshot.settings.intent.legacy_import.as_ref().is_some_and(|import| !import.titles.is_empty()) {
        return Err("Export is unavailable because this project has legacy titles that cannot be rendered yet.".into());
    }
    let spliced = snapshot.settings.intent.splices.is_some();
    // CC-82 native roots are a projection for trimming. Encode the full
    // frozen graph, including attached tracks, from the same revision.
    let native = !spliced && !snapshot.clips.is_empty()
        && session.project == ctx.project.zip(ctx.revision)
        && ctx.revision == Some(snapshot.revision.0);
    if snapshot.settings.intent.layouts_v1.caption==[0;2]
        && let Some(style)=&snapshot.settings.intent.caption_style {
        snapshot.settings.intent.layouts_v1.caption=[style.position.x,style.position.y]
            .map(|n|(n*100.).round().clamp(0.,100.) as u8);
    }
    if !native && snapshot.settings.intent.splices.as_ref() != session.splices.as_deref()
        || spliced && (snapshot.settings.intent != (ProjectIntent {
            animation: snapshot.settings.intent.animation.clone(),
            caption_style:snapshot.settings.intent.caption_style.clone(),layouts_v1:(*session.layouts_v1).clone(),frame_recipe:session.frame_recipe.clone(),poses:(*session.poses).clone(),focus:(*session.focus).clone(),animation_media:(*session.scene_media).clone(),scene_placements:(*session.scene_placements).clone(),
            stream_info: snapshot.settings.intent.stream_info.clone(),
            legacy_import: snapshot.settings.intent.legacy_import.clone(),
            captions: snapshot.settings.intent.captions.iter().filter(|t|snapshot.settings.intent.legacy_import.is_some()
                || t.format==crate::session::BAND).cloned().collect(),
            words: if snapshot.settings.intent.legacy_import.is_some() { snapshot.settings.intent.words.clone() } else { vec![] },
            audio_rows: session.audio_rows,
            track_types: (*session.track_types).clone(),
            layer_labels: (*session.layer_labels).clone(),
            acoustic: session.acoustic.clone(),
            connections:(*session.connections).clone(),
            automation:(*session.reviews).clone(),
            chapters:(*session.chapters).clone(),
            buses:(*session.buses).clone(),
            shots:(*session.shots).clone(),
            transitions: session.transitions.clone(),
            trade_show: (*session.trade_show).clone(),
            splices: snapshot.settings.intent.splices.clone(),
            // CC-82.06. Only the current head contributes rendered frames.
            timeline_inverse: snapshot.settings.intent.timeline_inverse.clone(),
            ..Default::default()
        }) || !snapshot.dependency_versions.is_empty()) {
        return Err("The timeline changed or contains edits this renderer cannot preserve.".into());
    }
    for dependency in &snapshot.dependencies {
        check()?;
        let path = &dependency.file.path;
        if path.canonicalize().unwrap_or_else(|_| path.clone()) == target_identity {
            return Err("Choose an output filename different from the project's asset files.".into());
        }
    }
    if !spliced && snapshot.clips.is_empty(){
        if session.sequence_seconds.is_some() || session.splices.is_some() {
            return Err("The authored timeline is missing from this export revision. Reopen the project and retry.".into());
        }
        // A source fallback cannot replace authored audio or graphics.
        if !snapshot.audio.is_empty() || !snapshot.graphics.is_empty()
            || !snapshot.maps.is_empty() || !snapshot.attachments.is_empty()
            || snapshot.settings.layouts.iter().any(|layout| !layout.layers.is_empty())
        {
            return Err("The timeline has edits but no video clip. Add a video clip before exporting.".into());
        }
        let asset=selected.ok_or("Select a source or author a sequence before exporting.")?;
        if !asset.inspected{return Err("Import or locate the selected source before exporting.".into());}
        let (sha256,bytes)=asset.identity.ok_or("The selected source has no verified content identity.")?;
        let id=asset.source_id.unwrap_or(sha256);
        if !snapshot.media.iter().any(|media|media.id.0==id){snapshot.media.push(MediaSource{display_name:Some(asset.name()).filter(|name|!name.is_empty()),id:SourceId(id),original:FileRecord{path:asset.path.clone(),sha256,bytes},streams:vec![],metadata:None,sampled_sha256:asset.sampled_sha256});}
    }
    let fallback=!spliced && snapshot.clips.is_empty();
    let simple=fallback && snapshot.settings.layouts.is_empty() && snapshot.dependencies.is_empty()
        && snapshot.dependency_versions.is_empty() && snapshot.settings.intent==ProjectIntent { shots:snapshot.settings.intent.shots.clone(), animation:snapshot.settings.intent.animation.clone(),animation_media:snapshot.settings.intent.animation_media.clone(),scene_placements:snapshot.settings.intent.scene_placements.clone(), stream_info:snapshot.settings.intent.stream_info.clone(), trade_show:snapshot.settings.intent.trade_show.clone(), ..Default::default() };
    let selected_id=selected.map(|asset|asset.source_id.or(asset.identity.map(|id|id.0))).flatten();
    let mut required=std::collections::BTreeSet::new();
    if fallback{required.insert(selected_id.ok_or("The selected source identity is unavailable.")?);}else{
        if let Some(pieces) = &session.splices {
            if !pieces.iter().any(|p| p.lanes & 5 != 0) {
                return Err("Add video to the timeline before exporting.".into());
            }
            required.extend(pieces.iter().map(|p| p.source));
            required.extend(session.frame_recipe.as_ref().and_then(|f|f.media));
        }
        required.extend(snapshot.clips.iter().map(|clip|clip.source.0));required.extend(snapshot.audio.iter().map(|track|track.source.0));
        required.extend(snapshot.graphics.iter().filter_map(|graphic|graphic.source.map(|source|source.0)));
        for layout in &snapshot.settings.layouts{required.extend(layout.layers.iter().filter_map(|graphic|graphic.source.map(|source|source.0)));}
    }
    // CC-213. A cold splice export must stage private decoder inputs. Tee
    // the initial verification pass into that workspace, never a second
    // full read. Warm exports can use the prepared movie or encoded LRU.
    let mut verified_inputs:Option<TimelineInputs>=if spliced && pending.is_none()
        // Resolving stacked video first can eliminate entirely hidden sources.
        && !session.splices.iter().flat_map(|v|v.iter()).any(|p|p.lanes&1!=0 && p.track.is_some())
        && recent.lock().is_ok_and(|entries|entries.is_empty()) {
        Some((tempfile::tempdir().map_err(|_|"Cannot reserve timeline storage.")?,Default::default()))
    }else{None};
    let mut grants=std::collections::BTreeMap::new();let mut infos=std::collections::BTreeMap::new();
    for media in snapshot.media.iter_mut().filter(|media|required.contains(&media.id.0)){
        check()?;
        let allowed=session.approved.get(&media.original.path)==Some(&(media.original.sha256,media.original.bytes))
            ||session.items.iter().any(|asset|asset.path==media.original.path&&asset.inspected&&asset.identity==Some((media.original.sha256,media.original.bytes)));
        if !allowed{return Err("An export source is not authorized. Import or locate its original before exporting.".into());}
        if media.original.path==destination{return Err("Choose an output filename different from every source file.".into());}
        let before=media.original.path.symlink_metadata().map_err(|_|"An original is missing. Locate it before exporting.")?;
        if !before.is_file()||before.len()!=media.original.bytes{return Err("An original changed or is not a regular file.".into());}
        let mut file=File::open(&media.original.path).map_err(|_|"Cannot read an export original.")?;
        let mut digest=Sha256::new();let mut buffer=[0u8;65_536];let mut bytes=0u64;
        let mut copy=if let Some((scratch,_))=&verified_inputs
            && let Some(asset)=session.source_index.get(&media.id.0).and_then(|&i|session.items.get(i))
            && asset.path==media.original.path && asset.format!="WEBP-ANIM" {
            Some(tempfile::NamedTempFile::new_in(scratch.path()).map_err(|_|"Cannot stage timeline media.")?)
        }else{None};
        loop {
            use std::io::Write;
            check()?;
            let n=file.read(&mut buffer).map_err(|_|"Cannot verify an export original.")?;
            if n==0 {break;}
            bytes+=n as u64;
            if bytes>media.original.bytes {return Err("An original grew during export.".into());}
            digest.update(&buffer[..n]);
            if let Some(temp)=&mut copy {
                temp.write_all(&buffer[..n]).map_err(|_|"Insufficient space for timeline media.")?;
            }
        }
        let after=file.metadata().map_err(|_|"Cannot inspect an export original.")?;
        if bytes!=media.original.bytes||<[u8;32]>::from(digest.finalize())!=media.original.sha256||after.modified().ok()!=before.modified().ok(){return Err("An original changed since it was imported. Reauthorize it before exporting.".into());}
        if let (Some((scratch,paths)),Some(copy))=(&mut verified_inputs,copy) {
            let path=scratch.path().join(format!("input{}",paths.len()));
            copy.persist_noclobber(&path).map_err(|_|"Cannot finish staging timeline media.")?;
            paths.insert(media.id.0,(path,media.original.sha256,after));
        }
        // CC-84 / CC-214. The original just passed a full digest check. Reuse
        // its actual probe, never the lossy metadata stored in older documents.
        let info = match crate::session::INSPECTED.lock().ok().and_then(|cache| {
            cache.iter().find(|(id, _)| *id == (media.original.sha256, bytes)).map(|(_, info)| info.clone())
        }) {
            Some(info) => info,
            None => creator_probe::inspect(&media.original.path)?,
        };
        if info.streams.iter().any(|stream|stream.rotation!=0){return Err("This source has rotation metadata that the shared export compositor cannot yet apply safely.".into());}
        // CC-30 validates these clocks against the persisted stream index,
        // including still images used by layered compositions.
        media.streams = info.streams.iter().map(|stream| {
            Ok::<_, &'static str>(StreamDescriptor {
                index: stream.index,
                device: None,
                codec: stream.codec.clone(),
                time_base: Rate {
                    numerator: NonZeroU32::new(stream.time_base_den).ok_or("Invalid source clock.")?,
                    denominator: NonZeroU32::new(stream.time_base_num).ok_or("Invalid source clock.")?,
                },
                geometry: (stream.width > 0).then(|| Rect {
                    origin: Point { x: 0., y: 0. },
                    width: stream.width as f32,
                    height: stream.height as f32,
                }),
            })
        }).collect::<Result<_, _>>()?;
        media.metadata=Some(MediaMetadata{format:info.format.clone(),duration_ms:info.duration_ms,width:info.width,height:info.height});
        file.rewind().map_err(|_|"Cannot rewind an original.")?;grants.insert(media.id.0,Arc::new(Mutex::new(file)));infos.insert(media.id.0,info);
    }
    // CC-156.06. Recheck the archived final receipt against the frozen
    // original before any delivery cache lookup. An edit may split or move
    // an occurrence without changing its source revision. Hash each unique
    // source revision once, even when several cuts reference it.
    let mut receipts = std::collections::BTreeMap::new();
    for piece in session.splices.iter().flat_map(|v| v.iter()) {
        let Some((id, ..)) = session.scene_placements.get(&piece.id) else { continue };
        check()?;
        let binding = session.scene_media.get(id).ok_or("Missing animation revision.")?;
        let duration = if let Some(duration) = receipts.get(id) {
            *duration
        } else {
            let media = snapshot.media.iter().find(|m| m.id.0 == piece.source)
                .ok_or("Missing animation movie.")?;
            let info = infos.get(&piece.source).ok_or("Missing animation stream.")?;
            let [stream] = info.streams.as_slice() else { return Err("Unexpected animation streams.".into()) };
            if stream.kind != "video" || stream.codec != "qtrle"
                || info.width != binding.width || info.height != binding.height
                || u64::from(stream.frame_rate_num) * u64::from(binding.fps_denominator)
                    != u64::from(stream.frame_rate_den) * u64::from(binding.fps)
                || stream.frame_rate_den == 0 {
                return Err("Animation format changed. Reopen its source and render again.".into());
            }
            let duration = creator_animation_api::cc_156::plan_animation_placement(
                ctx, binding, Revision(binding.source_revision), media.original.sha256,
                0, PlacementMode::Insert, &[],
            ).map_err(|_| "Cannot verify final animation. Reopen its source and render again.")?;
            receipts.insert(id, duration);
            duration
        };
        if piece.offset < 0 || piece.offset.checked_add(piece.source_len.unwrap_or(piece.len))
            .is_none_or(|end| end > duration) {
            return Err("Animation extends beyond its verified frames.".into());
        }
    }
    if fallback{
        let id=selected_id.unwrap();let info=infos.get(&id).ok_or("The selected source cannot be inspected.")?;
        let video=info.streams.iter().find(|stream|stream.kind=="video").ok_or("Select a video or still image for video export.")?;
        // CC-213/214. Resolve this option only from the verified original.
        // Explicit rates and authored sequences always keep the chosen grid.
        if match_recording && video.frame_rate_den>0 && [30u32,60].iter().any(|f|f.checked_mul(video.frame_rate_den)==Some(video.frame_rate_num)){
            profile.video.as_mut().unwrap().fps=Rate{numerator:NonZeroU32::new(video.frame_rate_num/video.frame_rate_den).unwrap(),denominator:NonZeroU32::MIN};
        }
        // Only a loose image without a timeline has no authored interval.
        let millis=if creator_probe::is_still(&info.format){5000}else{info.duration_ms};
        // CC-26 / CC-30 / CC-214. An occurrence's original span must use
        // the actual stream clock. A millisecond UI duration is not that clock.
        let rate = Rate {
            numerator: NonZeroU32::new(video.time_base_den).ok_or("Invalid source clock.")?,
            denominator: NonZeroU32::new(video.time_base_num).ok_or("Invalid source clock.")?,
        };
        // The rounded container duration can extend past the last picture,
        // especially when exporting 30 fps captures at 60 fps.
        let ticks=video.duration_ts.filter(|_|!creator_probe::is_still(&info.format)).map(u128::from)
            .unwrap_or_else(||(u128::from(millis)*u128::from(rate.numerator.get())).div_ceil(1000*u128::from(rate.denominator.get())));
        let span=TimeSpan{start:Timestamp{ticks:0,rate},end_exclusive:Timestamp{ticks:i64::try_from(ticks).map_err(|_|"The source is too long.")?,rate}};
        let sequence = if creator_probe::is_still(&info.format) {
            let rate = Rate { numerator: NonZeroU32::new(1000).unwrap(), denominator: NonZeroU32::MIN };
            TimeSpan {
                start: Timestamp { ticks: 0, rate },
                end_exclusive: Timestamp { ticks: i64::try_from(millis).map_err(|_|"The source is too long.")?, rate },
            }
        } else { span };
        snapshot.clips=vec![Occurrence{id:ClipId(1),source:SourceId(id),stream:video.index,original:span,sequence}];
        // AAC packets can finish slightly before the last picture. Mix only the
        // declared interval and let delivery fill the remaining samples with silence.
        snapshot.audio=info.streams.iter().filter(|stream|stream.kind=="audio").map(|stream|{
            let mut scope=span;
            if let Some(length)=stream.duration_ts.and_then(|n|i64::try_from(n).ok())
                && i128::from(length)*i128::from(stream.time_base_num)*i128::from(rate.numerator.get())
                    < i128::from(span.end_exclusive.ticks)*i128::from(rate.denominator.get())*i128::from(stream.time_base_den)
            {
                let audio_clock=Rate{numerator:NonZeroU32::new(stream.time_base_den).unwrap(),denominator:NonZeroU32::new(stream.time_base_num).unwrap()};
                scope=TimeSpan{start:Timestamp{ticks:0,rate:audio_clock},end_exclusive:Timestamp{ticks:length,rate:audio_clock}};
            }
            AudioTrack{source:SourceId(id),stream:stream.index,scope,
                role:if snapshot.settings.intent.trade_show.get(&id)==Some(&stream.index) {AudioRole::Voice} else {AudioRole::System},muted:false,gain:GainEnvelope{points:vec![]}}
        }).collect();
        snapshot.maps.clear();
    }
    let video=profile.video.as_ref().unwrap();
    let mut layout=snapshot.settings.layouts.first().cloned().unwrap_or_else(||LayoutVariant{aspect:Rate{numerator:NonZeroU32::new(video.width).unwrap(),denominator:NonZeroU32::new(video.height).unwrap()},crop:Rect{origin:Point{x:0.,y:0.},width:1.,height:1.},style:FrameStyle{background:Background::Solid([0,0,0,255]),padding:0.,radius:0.,blur:0.,shadow:0.},layers:vec![]});
    layout.aspect=Rate{numerator:NonZeroU32::new(video.width).unwrap(),denominator:NonZeroU32::new(video.height).unwrap()};
    if native && let Some(frame)=&session.frame_recipe
        && (frame.fill || frame.crop!=[0;4]) {
        // Graph layouts store source pixels. Apply the selected destination's
        // crop to the original bounds, never the last encoded preview.
        let source=snapshot.clips.iter().find_map(|c|snapshot.media.iter()
            .find(|m|m.id==c.source)?.streams.iter()
            .find(|s|s.index==c.stream)?.geometry.as_ref())
            .ok_or("The recording has no video bounds for this crop.")?;
        let [l,t,r,b]=frame.crop.map(|n|f32::from(n)/100.);
        let mut w=source.width*(1.-l-r);
        let mut h=source.height*(1.-t-b);
        let (cx,cy)=(source.width*l+w/2.,source.height*t+h/2.);
        if frame.fill {
            let aspect=video.width as f32/video.height as f32;
            w=w.min(h*aspect);
            h=h.min(w/aspect);
        }
        layout.crop=Rect{origin:Point{x:cx-w/2.,y:cy-h/2.},width:w,height:h};
    }
    // Verify the selected MOV/WebM combination before any output, including
    // cached copies and timelines which bypass the regular scene compiler.
    if spliced || matches!(profile.container.as_str(), "mov"|"webm") {
        if let Review::Blocked(reasons) = creator_delivery::cc_216::review_mov_webm_profiles(
            ctx, std::slice::from_ref(&profile), &options, &[],
        ).map_err(|_| "The timeline profile check was cancelled or invalid.")? {
            return Err(reasons.join(" "));
        }
    }
    let (view, pins) = if spliced {
        (None, None)
    } else {
        let (view, pins) = creator_media_scene(ctx, &snapshot, &layout)?;
        (Some(view), Some(pins))
    };
    let (content, credits) = creator_platform::cc_007::isolate_delivery_layers(
        ctx, &snapshot, view,
    ).map_err(|error| match error {
        creator_contracts::Failure::Cancelled(_) => "Export cancelled.",
        creator_contracts::Failure::Invalid("CC-07 credits") => "Check the author, license and source of the project assets before exporting.",
        creator_contracts::Failure::Invalid("CC-07 captions") => "Burn-in requires one aligned caption track, the default text style and a consistent video canvas. No output was replaced.",
        creator_contracts::Failure::Invalid("CC-07 composition") => "Export stopped because the rendered layers differ from the project. Reopen the saved edit and retry.",
        _ => "Cannot export the current scene. Check the project revision and retry.",
    })?;
    let scene = content.zip(pins);
    let estimates = creator_delivery::cc_213::estimate_delivery_variants(
        ctx, &snapshot, std::slice::from_ref(&profile), &[],
    )
    .map_err(|_| "Cannot estimate this project interval and output profile.")?;
    let estimate=estimates.into_iter().next().ok_or("No output profile.")?;
    let duration=estimate.duration
    .ok_or("The project has no exportable duration.")?;
    let previous=match destination.symlink_metadata(){Ok(meta)=>{
        if !meta.is_file(){return Err("The destination is not a regular file.".into());}
        let mut file=File::open(&destination).map_err(|_|"Cannot read the existing output.")?;let mut hash=Sha256::new();let mut bytes=0;let mut buffer=[0u8;65_536];loop{check()?;let n=file.read(&mut buffer).map_err(|_|"Cannot verify the existing output.")?;if n==0{break;}hash.update(&buffer[..n]);bytes+=n as u64;}Some((hash.finalize().into(),bytes))
    },Err(error)if error.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the output destination.".into())};
    // CC-06.08. Retain this frozen request and its original destination
    // identity on the blocking owner. Speculative previews never wait.
    use creator_platform::cc_006::{evaluate_local_access, LocalRequirement};
    // CC-214. Helpers inherit the container, not the user's dynamic output
    // folder grant. Only the editor publishes into that folder after validation.
    let scratch = if creator_resources::file_access::sandboxed() {
        creator_resources::file_access::scratch_directory()
    } else {
        parent.clone()
    };
    let available_space = || {
        let free = fs4::available_space(&parent)?;
        if scratch == parent { Ok(free) } else { fs4::available_space(&scratch).map(|v| free.min(v)) }
    };
    let admit = |required, mut available| -> Result<bool, String> {
        let mut parked = false;
        loop {
            check()?;
            match evaluate_local_access(ctx, "Export", LocalRequirement::Storage {
                available, required,
            }).map_err(|_| "Export cancelled.")? {
                AccessDecision::Available => {
                    if parked { writing(0, "Resuming export", 0, 0); }
                    return Ok(parked);
                }
                AccessDecision::Deferred(_) if !preparing => {
                    writing(0, "Export queued · Free disk space to resume or cancel and change folders", 0, 0);
                    parked = true;
                    for _ in 0..10 {
                        check()?;
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    available = available_space();
                }
                AccessDecision::Deferred(reason) | AccessDecision::NeedsPermission(reason)
                | AccessDecision::Unavailable(reason) | AccessDecision::NeedsDevice(reason) => return Err(reason),
            }
        }
    };
    let temp = loop {
        match tempfile::Builder::new().prefix(".ccpro-export-").tempdir_in(&scratch) {
            Ok(dir) => break dir,
            Err(error) => { admit(1, Err(error))?; }
        }
    };
    // Freeze the canonical authored document using the existing serializer,
    // including graphics, gains, source digests and timing. No partial UI hash
    // can stand in for a complete project revision.
    let frozen=temp.path().join("frozen.projectdb");
    creator_storage::cc_032::save_transactional_snapshot(ctx,ProjectCommand::Create(&snapshot),&frozen).map_err(|failure| match failure {
        creator_contracts::Failure::Cancelled(_) => "Export cancelled.",
        creator_contracts::Failure::Invalid("CC-30") => INVALID_TIMING,
        creator_contracts::Failure::Unavailable(_) => SNAPSHOT_STORAGE,
        _ => INVALID_SNAPSHOT,
    })?;
    let db=rusqlite::Connection::open_with_flags(&frozen,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_|"Cannot read the frozen export identity.")?;
    let canonical:Vec<u8>=db.query_row("SELECT digest FROM revisions LIMIT 1",[],|row|row.get(0)).map_err(|_|"Cannot read the frozen project digest.")?;
    let mut identity=Sha256::new();identity.update(&canonical);identity.update(serde_json::to_vec(&profile).map_err(|_|"Cannot freeze the output profile.")?);identity.update(format!("{options:?}").as_bytes());options.project_digest=identity.finalize().into();
    // The first autosave assigns a real project ID to an unedited source.
    // Keep the actual frozen digest for job ownership. Only the byte cache
    // ignores that transient ID, and only on a single revision-zero source.
    let mut reuse = options.project_digest;
    if simple && snapshot.revision.0 == 0 && snapshot.media.len() == 1 {
        let document: String = db
            .query_row("SELECT document FROM revisions LIMIT 1", [], |row| row.get(0))
            .map_err(|_| "Cannot read the frozen source.")?;
        let mut model: serde_json::Value =
            serde_json::from_str(&document).map_err(|_| "Invalid frozen source.")?;
        model["project_id"] = serde_json::Value::Null;
        let mut settings = options.clone();
        settings.project_digest = [0; 32];
        reuse = Sha256::new()
            .chain_update(b"ccpro-source-cache/1")
            .chain_update(
                serde_json::to_vec(&(model, &profile)).map_err(|_| "Cannot freeze the source profile.")?,
            )
            .chain_update(format!("{settings:?}"))
            .finalize()
            .into();
    }
    drop(db);
    let staged = temp.path().join(format!("output.{}", profile.container));
    // Pin the complete project, input digests, interpretation and Performance
    // policy. Cached bytes never skip original checks or final verification.
    let key: [u8; 32] = Sha256::new()
        .chain_update(reuse)
        .chain_update(format!("{mode:?}/{high_quality}"))
        .finalize()
        .into();
    // Capture the destination identity before waiting. A concurrent edit,
    // changed Performance policy or replacement file cannot slip through.
    let mut prepared = None;
    if let Some(receiver) = pending {
        loop {
            check()?;
            match receiver.recv_timeout(Duration::from_millis(50)) {
                Ok((dir, record, id)) if id == key => {
                    prepared = Some((dir, record));
                    break;
                }
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                _ => break,
            }
        }
    }
    // CC-06.08. A long chooser or preparation can outlive the startup
    // hardware sample. Recheck on this worker using the requested policy.
    let mut available = creator_resources::Hardware::detect().budget(&settings);
    let mut limit = (available.memory_bytes / 32).min(256 << 20);
    let hit = recent.lock().ok().and_then(|mut entries| {
        while entries
            .iter()
            .map(|(_, bytes, _)| bytes.len() as u64)
            .sum::<u64>()
            > limit
        {
            entries.pop_back();
        }
        let index = entries.iter().position(|(k, _, _)| *k == key)?;
        let entry = entries.remove(index)?;
        let data = (entry.1.clone(), entry.2);
        entries.push_front(entry);
        Some(data)
    });
    let cached = hit.is_some();
    if !cached && prepared.is_none() {
        // Quality mode has no exact rate. Do not reject a valid output on
        // the basis of a guessed compression ratio.
        let bytes = if options.rate_control == "Quality" { 1 } else {
            let seconds = duration.as_secs_f64();
            let rate = options.video_bitrate(&profile, seconds)?
                .saturating_add(options.audio_bitrate(&profile));
            (rate as f64 * seconds / 8.).ceil() as u64
        };
        if admit(bytes.max(1), available_space())? {
            available = creator_resources::Hardware::detect().budget(&settings);
        }
        // Use the same eight RGBA surfaces as the CPU fallback. Keep
        // explicit user ceilings distinct from transient memory pressure.
        let required = (u64::from(video.width) * u64::from(video.height)).saturating_mul(32);
        let mut parked = false;
        while available.memory_bytes < required {
            if preparing || available.requested_bytes < required {
                return Err("Raise the RAM budget in Settings → Performance or choose a smaller resolution.".into());
            }
            writing(0, "Export queued · Free memory to resume", 0, 0);
            parked = true;
            for _ in 0..10 {
                check()?;
                std::thread::sleep(Duration::from_millis(100));
            }
            available = creator_resources::Hardware::detect().budget(&settings);
        }
        if parked { writing(0, "Resuming export", 0, 0); }
        limit = (available.memory_bytes / 32).min(256 << 20);
    }
    let budget = ResourceBudget {
        ram_bytes: available.memory_bytes,
        threads: available.threads.saturating_sub(usize::from(preparing)).max(1),
        ..Default::default()
    };
    let mut encoded=None;
    if let Some((data, digest))=hit.filter(|_|prepared.is_none()) {
        use std::io::Write;
        admit(data.len() as u64, available_space())?;
        progress(0, 1, Duration::ZERO, "Verified cache");
        writing(0, "Writing cached media", 0, 0);
        let mut file=File::create_new(&staged).map_err(|_|"Cannot stage a cached export.")?;
        // Immutable LRU entries retain the digest that passed publication.
        // CC-221 still checks the newly written bytes on disk.
        for chunk in data.chunks(1024*1024){
            check()?;file.write_all(chunk).map_err(|_|"Cannot write the cached export.")?;
        }
        encoded=Some(FileRecord{path:staged.clone(),bytes:data.len() as u64,sha256:digest});
    } else if let Some((_dir,mut record)) = prepared {
        progress(0, 1, Duration::ZERO, "Prepared timeline");
        writing(0, "Writing prepared media", 0, 0);
        if std::fs::rename(&record.path, &staged).is_err() {
            // Independent volumes cannot share a rename. Stream bounded blocks.
            admit(record.bytes, available_space())?;
            use std::io::Write;
            let mut src = File::open(&record.path).map_err(|_| "Cannot open prepared video.")?;
            let mut dst = File::create_new(&staged).map_err(|_| "Cannot stage prepared video.")?;
            let mut block = vec![0; 1024 * 1024];
            loop {
                check()?;
                let n = src.read(&mut block).map_err(|_| "Cannot read prepared video.")?;
                if n == 0 {
                    break;
                }
                dst.write_all(&block[..n])
                    .map_err(|_| "Cannot copy prepared video.")?;
            }
        }
        record.path = staged.clone();
        encoded = Some(record);
    } else if spliced {
        // CC-214-sub-1. A composited sequence still has an independent
        // encode stage. Keep the frozen graph and audio identical on retry.
        use creator_delivery::cc_214::{available_encoders, capture};
        use creator_resources::Mode;
        let software = options.video_encoder(&profile)?;
        let ticks = session
            .splices
            .as_ref()
            .and_then(|cuts| cuts.iter().map(|p| p.start + p.len).max())
            .ok_or("Empty timeline.")?;
        let total = u64::try_from(
            (ticks as u128 * u128::from(video.fps.numerator.get()))
                .div_ceil(48000 * u128::from(video.fps.denominator.get())),
        )
        .map_err(|_| "Timeline frame count exceeds the delivery clock.")?;
        let hardware = mode != Mode::Cpu && software != "libvpx-vp9";
        progress(
            0,
            total,
            Duration::ZERO,
            if hardware {
                "Checking timeline encoders"
            } else {
                "Preparing timeline"
            },
        );
        let mut candidates = Vec::new();
        if hardware {
            let installed = available_encoders(ctx)?;
            let hevc = software == "libx265";
            if cfg!(all(
                target_arch = "x86_64",
                any(target_os = "linux", target_os = "windows")
            )) {
                let nv = if hevc { "hevc_nvenc" } else { "h264_nvenc" };
                if installed.contains(nv) {
                    // If every picture fits the largest native canvas, composite
                    // there and upload once. Never downsample a larger overlay.
                    let native = session
                        .splices
                        .iter()
                        .flat_map(|cuts| cuts.iter())
                        .filter(|p| p.lanes & 5 != 0)
                        .try_fold((0, 0), |(w, h), p| {
                            let a = session.items.get(*session.source_index.get(&p.source)?)?;
                            if a.width == 0
                                || a.height == 0
                                || p.lanes != 4
                                    && u64::from(a.width) * u64::from(video.height)
                                        != u64::from(a.height) * u64::from(video.width)
                            {
                                return None;
                            }
                            Some((w.max(a.width), h.max(a.height)))
                        });
                    if let Some((w, h)) = native
                        && w < video.width
                        && h < video.height
                        && w % 2 == 0
                        && h % 2 == 0
                        && u64::from(w) * u64::from(video.height) == u64::from(h) * u64::from(video.width)
                    {
                        candidates.push((nv, "CPU edits · CUDA scale · NVENC", None, native));
                    }
                    candidates.push((nv, "CPU edits · NVIDIA NVENC", None, None));
                }
                let amf = if hevc { "hevc_amf" } else { "h264_amf" };
                let va = if hevc { "hevc_vaapi" } else { "h264_vaapi" };
                if cfg!(target_os = "windows") && installed.contains(amf) {
                    candidates.push((amf, "CPU edits · AMD AMF", None, None));
                } else if cfg!(target_os = "linux") && installed.contains(va) {
                    for node in std::fs::read_dir("/sys/class/drm")
                        .into_iter()
                        .flatten()
                        .flatten()
                    {
                        let name = node.file_name();
                        if name.to_string_lossy().starts_with("renderD")
                            && std::fs::read_to_string(node.path().join("device/vendor"))
                                .is_ok_and(|s| s.trim() == "0x1002")
                        {
                            candidates.push((
                                va,
                                "CPU edits · AMD VAAPI",
                                Some(PathBuf::from("/dev/dri").join(name)),
                                None,
                            ));
                            break;
                        }
                    }
                }
            } else if cfg!(all(target_arch = "aarch64", target_os = "macos")) {
                let vt = if hevc {
                    "hevc_videotoolbox"
                } else {
                    "h264_videotoolbox"
                };
                if installed.contains(vt) {
                    candidates.push((vt, "CPU edits · VideoToolbox", None, None));
                }
            }
        }
        candidates.push((
            software,
            match software {
                "libvpx-vp9" => "CPU · Timeline · VP9",
                "libx265" if hardware => "CPU fallback · x265",
                "libx265" => "CPU · Timeline · x265",
                _ if hardware => "CPU fallback · x264",
                _ => "CPU · Timeline · x264",
            },
            None,
            None,
        ));
        let mut inputs=match verified_inputs {
            Some(inputs)=>inputs,
            None=>(tempfile::tempdir().map_err(|_|"Cannot reserve timeline storage.")?,Default::default()),
        };
        let mut retry_on_cpu = false;
        for (index, (encoder, route, device, native)) in candidates.into_iter().enumerate() {
            check()?;
            if retry_on_cpu && encoder != software {
                continue;
            }
            let attempt = temp
                .path()
                .join(format!("timeline-{index}-{encoder}.{}", profile.container));
            let (cmd, _) = render_splices(
                ctx,
                &session,
                Some(&attempt),
                budget.threads,
                Some((&profile, &options, encoder, device.as_deref(), native)),
                None,
                &mut inputs,
            )?;
            let began = std::time::Instant::now();
            // Report a device only once it has returned a frame. The build's
            // encoder list alone cannot confirm a working driver or session.
            if encoder == software {
                progress(0, total, Duration::ZERO, route);
            }
            let started = std::sync::atomic::AtomicBool::new(false);
            let notify = |n: u64| {
                if n > 0 {
                    started.store(true, Ordering::Release);
                    progress(n.min(total), total, began.elapsed(), route);
                }
            };
            if let Err(error) = capture(ctx, cmd, 1024, Duration::from_secs(86400), Some((&notify, None))) {
                check()?;
                if encoder == software || error != creator_delivery::cc_214::DEVICE_FAILURE {
                    return Err(format!("{route} failed. {error}"));
                }
                // Before the first frame another available hardware route
                // may qualify. An interrupted encode gets one CPU restart.
                retry_on_cpu = started.load(Ordering::Acquire);
                if retry_on_cpu {
                    progress(0, total, Duration::ZERO, "Device lost · restarting on CPU");
                }
                continue;
            }
            std::fs::rename(attempt, &staged).map_err(|_| "Cannot stage the timeline output.")?;
            progress(total, total, began.elapsed(), route);
            break;
        }
        let output = &staged;
        let mut buffer = vec![0; 256 * 1024];
        use std::io::Read as _;
        let mut file = std::fs::File::open(output).map_err(|_| "Timeline output missing.")?;
        let mut hash = Sha256::new();
        let mut bytes = 0;
        loop {
            check()?;
            let n = file
                .read(&mut buffer)
                .map_err(|_| "Cannot verify timeline output.")?;
            if n == 0 {
                break;
            }
            hash.update(&buffer[..n]);
            bytes += n as u64;
        }
        encoded = Some(FileRecord {
            path: output.to_path_buf(),
            sha256: hash.finalize().into(),
            bytes,
        });
    } else if simple && let Some((scene,pins)) = &scene && let Some(id)=selected_id && let Some(file)=grants.get(&id)
        && infos.get(&id).is_some_and(|i|i.streams.first().is_some_and(|s|s.codec=="h264" && !s.alpha)) {
        encoded=creator_delivery::cc_214::encode_accelerated_mp4(ctx,scene,&profile,&staged,pins,file,&options,budget,mode,high_quality,progress)?;
    }
    let encoded=match encoded {
        Some(record)=>record,
        None=>{
            check()?;
            let (scene,pins) = scene.ok_or("Timeline rendering failed.")?;
            creator_delivery::cc_214::encode_cpu_mp4(ctx,&scene,&profile,&staged,&pins,&grants,&options,budget,
                &|done,total,time|progress(done,total,time,"CPU · compositor"))?
        }
    };
    writing(0, "Checking the original media", 0, 0);
    // A still cache or completed decoder may outlive an edited original.
    // Recheck every original before committing the destination.
    let recheck = || -> Result<(), String> {
        use rayon::prelude::*;
        let validate = |media: &MediaSource| -> Result<(), String> {
            check()?;
            let mut file = grants
                .get(&media.id.0)
                .ok_or("An export grant disappeared.")?
                .lock()
                .map_err(|_| "An export grant is unavailable.")?;
            file.rewind().map_err(|_| "Cannot recheck an export original.")?;
            let mut digest = Sha256::new();
            let mut remaining = media.original.bytes;
            let mut buffer = vec![0; 256 * 1024];
            loop {
                check()?;
                let n = file
                    .read(&mut buffer)
                    .map_err(|_| "Cannot recheck an export original.")?;
                if n == 0 {
                    break;
                }
                remaining = remaining
                    .checked_sub(n as u64)
                    .ok_or("An original grew during export.")?;
                digest.update(&buffer[..n]);
            }
            if remaining != 0 || <[u8; 32]>::from(digest.finalize()) != media.original.sha256 {
                return Err("An original changed during export. The previous destination was kept.".into());
            }
            Ok(())
        };
        let inputs = snapshot
            .media
            .iter()
            .filter(|media| required.contains(&media.id.0))
            .collect::<Vec<_>>();
        let workers = budget.threads.saturating_sub(2).min(3).min(inputs.len());
        if workers > 1
            && inputs.iter().any(|m| m.original.bytes >= 1024 * 1024)
            && let Ok(pool) = rayon::ThreadPoolBuilder::new().num_threads(workers).build()
        {
            pool.install(|| inputs.into_par_iter().try_for_each(validate))
        } else {
            inputs.into_iter().try_for_each(validate)
        }
    };
    // Collect verified bytes during the required final read. Avoid reopening
    // and hashing the entire published file just to populate the bounded LRU.
    let mut data = Vec::new();
    let collect = !preparing && !cached
        && encoded.bytes <= limit
        && usize::try_from(encoded.bytes).is_ok_and(|n| data.try_reserve_exact(n).is_ok());
    let result = creator_delivery::cc_221::publish_verified_output(
        ctx,
        &encoded,
        &profile,
        &destination,
        duration,
        options.channels,
        previous,
        budget.threads,
        collect.then_some(&mut data),
        mode,
        if preparing { &[] } else { &credits },
        &recheck,
        writing,
    )?;
    if collect
        && data.len() as u64 == result.file.bytes
        && let Ok(mut slot) = recent.lock()
    {
        while slot.len() >= 8
            || slot.iter().map(|(_, b, _)| b.len() as u64).sum::<u64>() + result.file.bytes > limit
        {
            slot.pop_back();
        }
        slot.push_front((key, Arc::new(data), result.file.sha256));
    }
    Ok((result.file,key,!preparing && !credits.is_empty(),estimate.review))
}

// CC-39 / CC-214. Keep the same immutable scene compiler used by preview.
fn creator_media_scene(ctx:&TaskContext,snapshot:&ProjectSnapshot,layout:&LayoutVariant)->Result<(ScenePlan,creator_delivery::cc_214::ScenePins),String>{
    creator_delivery::cc_214::compile_scene(ctx,snapshot,layout)
}

pub(super) type TimelineInputs = (
    tempfile::TempDir,
    std::collections::BTreeMap<[u8; 32], (std::path::PathBuf, [u8; 32], std::fs::Metadata)>,
);

/// CC-52 / CC-82 / CC-85 / CC-119 / CC-214. One edit decision list for preview and
/// delivery. The low resolution seek cache is never used as an export input.
pub(super) fn render_splices(
    ctx: &TaskContext,
    session: &Session,
    output: Option<&std::path::Path>,
    threads: usize,
    delivery: Option<(&DeliveryProfile, &EncodingOptions, &str, Option<&std::path::Path>, Option<(u32, u32)>)>,
    playback: Option<(bool, i64, i64, u32, u32, Option<(
        &creator_ui::cc_052::ChunkMap, &creator_ui::cc_052::MonitorSources,
    )>)>,
    inputs: &mut TimelineInputs,
) -> Result<(std::process::Command, Option<std::fs::File>), String> {
    use creator_delivery::cc_214::{audio_encoder, tool};
    use sha2::{Digest as _, Sha256};
    use std::{
        collections::BTreeSet,
        fs::File,
        io::{Read, Write},
        process::Command,
    };

    let pieces = session.splices.as_ref().ok_or("No authored timeline.")?;
    // CC-92/95/97. Session indexes belong to a committed head. A private
    // single-source preview or mix can temporarily replace the timeline.
    let occurrence = |id| session.occurrence_index.get(&id)
        .and_then(|&i| pieces.get(i)).filter(|p| p.id == id)
        .or_else(|| pieces.iter().find(|p| p.id == id));
    let source = |id| session.source_index.get(&id).and_then(|&i| session.items.get(i))
        .filter(|a| a.source_id.or_else(||a.identity.map(|v|v.0))==Some(id))
        .or_else(||session.items.iter().find(|a|a.source_id.or_else(||a.identity.map(|v|v.0))==Some(id)));
    // CC-119. A solo outside the playback window still silences other clips.
    let solo = pieces.iter().any(|p| p.lanes & 2 != 0 && p.mix.is_some_and(|m| m.solo));
    let (begin, end, lanes) = if let Some((visual, begin, end, _, _, _)) = playback {
        (begin, end, if visual { 1 } else { 2 })
    } else {
        (
            0,
            pieces
                .iter()
                .map(|p| p.start + p.len)
                .max()
                .ok_or("Empty timeline.")?,
            3,
        )
    };
    let duration = end - begin;
    // Seek into the first intersecting cut instead of decoding the prefix.
    // CC-87. Source offsets differ from elapsed timeline time after a speed edit.
    let mut pieces = creator_timeline::cc_081::resolve_selection_drag(pieces, begin, end, 7, 0);
    pieces.retain(|p| p.lanes & lanes != 0 || lanes & 1 != 0 && p.lanes == 4);
    // Resolve opaque video at cut boundaries before opening any decoders.
    // Highest video row wins. Retain every linked sound independently.
    let mut windows = Vec::new();
    let targeted = session.scene_placements.values().any(|v|v.4.is_some());
    if targeted && !pieces.iter().any(|p| p.lanes & 1 != 0 && p.track.is_some()) {
        windows.extend(pieces.iter().filter(|p|p.lanes & 1 != 0).map(|p|(0,p.start,p.start+p.len)));
    }
    if lanes & 1 != 0 && pieces.iter().any(|p| p.lanes & 1 != 0 && p.track.is_some()) {
        let mut events = Vec::new();
        let mut visible = Vec::new();
        for (i, p) in pieces.iter().enumerate() {
            if p.lanes & 1 != 0 {
                events.push((p.start, true, p.track.unwrap_or_default(), i));
                events.push((p.start + p.len, false, p.track.unwrap_or_default(), i));
            }
            if p.lanes & !1 != 0 {
                visible.push(Splice {
                    lanes: p.lanes & !1,
                    ..*p
                });
            }
        }
        events.sort_unstable();
        let mut stack = std::collections::BTreeMap::<u32, usize>::new();
        let mut last = 0;
        for (at, enter, track, index) in events {
            if at > last
                && let Some((_, &top)) = stack.last_key_value()
            {
                let p = pieces[top];
                if targeted {windows.push((p.track.unwrap_or_default(),last,at));}
                if let Some(prev) = visible.last_mut()
                    && prev.lanes == 1
                    && prev.id == p.id
                    && prev.start + prev.len == last
                {
                    let slice = creator_timeline::cc_081::resolve_selection_drag(
                        std::slice::from_ref(&p), prev.start, at, 7, 0,
                    )[0];
                    prev.len = slice.len;
                    prev.source_len = slice.source_len;
                } else {
                    let part = creator_timeline::cc_081::resolve_selection_drag(
                        std::slice::from_ref(&p), last, at, 7, 0,
                    )[0];
                    visible.push(Splice {
                        start: last,
                        lanes: 1,
                        gain: None, mix: None,
                        track: None,
                        ..part
                    });
                }
            }
            if enter {
                stack.insert(track, index);
            } else {
                stack.remove(&track);
            }
            last = at;
        }
        visible.sort_by_key(|p| (p.start, p.id));
        pieces = visible;
    }
    // CC-89. Replace just the selected picture interval. Unrelated layers
    // and sound retain their clocks. Graphics blend before compositing.
    use creator_contracts::domain::TransitionStyle::*;
    let mut blends = std::collections::BTreeMap::new();
    let mut graphic_blends = std::collections::BTreeMap::new();
    // (timeline start, occurrence, source offset) identifies each side even
    // for a transition inside one shot. Only the blend surface spans the
    // entire highlight. Its source clock stops at the selected edge.
    let mut edge_holds = std::collections::BTreeMap::new();
    let mut fades = String::new();
    if lanes & 1 != 0 {
        let originals = session.splices.as_deref().ok_or("No video sequence.")?;
        for t in session.transitions.iter().filter(|t| !t.bypass && t.start < end && t.end > begin) {
            let (checked, pair, _) = creator_timeline::cc_089::plan_cut_transition(
                originals, (t.start,t.end), None, Some(t), t.style, |p| source(p.source)
                    .map(|a| (a.duration_ms as i64).saturating_mul(48)))?;
            if checked != *t { return Err("Clips or handles changed. Review the transition.".into()); }
            let start = t.start.max(begin) - begin;
            let stop = t.end.min(end) - begin;
            if matches!(t.style, FadeIn|FadeOut|Fade) {
                // The gap between two shots is already black. Complete the
                // outgoing fade before it, then start the incoming one at zero.
                let left_end=originals.iter().find(|p|p.id==t.left)
                    .map_or(t.cut,|p|t.cut.min(p.start+p.len));
                let right_start=originals.iter().find(|p|p.id==t.right)
                    .map_or(t.cut,|p|t.cut.max(p.start));
                for (direction,a,b) in [
                    ("out",t.start,if t.style==Fade {left_end} else {t.end}),
                    ("in",if t.style==Fade {right_start} else {t.start},t.end),
                ] {
                    if (direction=="in" && t.style==FadeOut) || (direction=="out" && t.style==FadeIn) { continue; }
                    let sec = |tick:i64|tick as f64 / 48000.;
                    let gate = format!("gte(t,{:.9})*lt(t,{:.9})",sec(a),sec(b));
                    fades.push_str(&format!(",fade=t={direction}:st={:.9}:d={:.9}:enable='{gate}'",sec(a),sec(b-a)));
                }
                continue;
            }
            if t.style==SmashCut { continue; }
            let graphic = pair.iter().find(|p|p.lanes==4);
            let video = pair.iter().any(|p|p.lanes==1);
            let mut next = Vec::with_capacity(pieces.len()+3);
            for p in pieces {
                let affected = video && p.lanes & 1 != 0
                    || p.lanes==4 && (p.id==t.left || p.id==t.right);
                if !affected || p.start >= stop || p.start+p.len <= start {
                    next.push(p);
                    continue;
                }
                if p.lanes & 2 != 0 { next.push(Splice{lanes:2,..p}); }
                for (lo,hi) in [(p.start,start),(stop,p.start+p.len)] {
                    if lo<hi {
                        let part = creator_timeline::cc_081::resolve_selection_drag(
                            std::slice::from_ref(&p),lo,hi,7,0)[0];
                        next.push(Splice{lanes:p.lanes&5,start:lo,..part});
                    }
                }
            }
            let mut windows = if t.fit {
                let mut windows = Vec::with_capacity(2);
                for side in pair {
                    let until = side.start + side.len;
                    // A seek in the held tail needs only the last second of
                    // preroll. Before the incoming cut keep its first picture.
                    let lo = if begin >= until { (until - 48_000).max(side.start) }
                        else { begin.max(side.start) };
                    let hi = if end <= side.start { side.start.saturating_add(48_000).min(until) }
                        else { end.min(until) };
                    let mut part = creator_timeline::cc_081::resolve_selection_drag(
                        std::slice::from_ref(&side), lo, hi, 7, 0,
                    )[0];
                    edge_holds.insert((start, part.id, part.offset), (part.len, lo - begin));
                    part.source_len = Some(part.source_len.unwrap_or(part.len));
                    part.start = start;
                    part.len = stop - start;
                    windows.push(part);
                }
                windows
            } else {
                creator_timeline::cc_081::resolve_selection_drag(&pair,begin,end,7,0)
            };
            if windows.len()!=2 {return Err("Cannot resolve transition inputs.".into());}
            if let Some(layer)=graphic {
                // A mixed cut also uses the alpha compositor. Keep both
                // halves adjacent at the selected graphic's stacking depth.
                for p in &mut windows {
                    p.lanes=4;
                    p.track=layer.track;
                    graphic_blends.insert((start,p.id),(*t,layer.id));
                }
            } else {
                blends.insert(start,*t);
            }
            next.extend(windows);
            next.sort_by_key(|p|p.start);
            pieces=next;
        }
    }
    let (dw, dh, num, den) = if let Some((profile, opts, ..)) = delivery {
        opts.validate(profile)?;
        let v = profile.video.as_ref().ok_or("Video profile required.")?;
        (v.width, v.height, v.fps.numerator.get(), v.fps.denominator.get())
    } else {
        let height = playback.map_or(360, |p| p.4);
        let [a,b]=session.layouts_v1.size;
        let (a,b)=if b==0{(16,9)}else{(a,b)};
        let height=height.min((3840*b/a/2*2).max(2));
        ((height*a/b/2*2).max(2),height,60,1)
    };
    let native = delivery.and_then(|d| d.4);
    let (w, h) = native.unwrap_or((dw, dh));
    let audio = delivery.is_none_or(|(p, ..)| p.audio_codec.is_some());
    let check = || {
        if ctx.cancelled.load(Ordering::Acquire) {
            Err("Timeline cancelled.")
        } else {
            Ok(())
        }
    };
    let (scratch, paths) = inputs;
    let mut seen = BTreeSet::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut sequential = BTreeSet::new();
    let mut indexed = std::collections::BTreeMap::new();
    let mut originals = std::collections::BTreeMap::new();
    // Stage each approved original once. The decoder never reopens a mutable
    // external path after verification, including on a seek backwards.
    let backdrop=session.frame_recipe.as_ref().filter(|_|lanes&1!=0);
    let media=backdrop.and_then(|f|f.media);
    let extra=media.map(|source|Splice{id:0,source,start:0,offset:0,len:duration,lanes:4,source_len:None,paired_audio:None,track:None,gain:None,mix:None});
    for piece in pieces.iter().chain(extra.iter()) {
        check()?;
        if !seen.insert(piece.source) {
            continue;
        }
        let asset = source(piece.source)
            .ok_or("Missing timeline original.")?;
        let (digest, bytes) = asset
            .identity
            .filter(|id| {
                asset.inspected
                    && asset.unavailable.is_none()
                    && session.approved.get(&asset.path) == Some(id)
            })
            .ok_or("Reconnect the timeline original.")?;
        let stat = asset
            .path
            .symlink_metadata()
            .map_err(|_| "Timeline source unavailable.")?;
        if !stat.is_file() || stat.len() != bytes {
            return Err("Timeline original changed.".into());
        }
        if matches!(playback, Some((.., Some(_)))) {
            originals.insert(piece.source, std::sync::Arc::new((asset.path.clone(), stat.clone())));
        }
        // CC-43 / CC-52. Only the visual monitor can use derivatives.
        // All cuts on this input must be ready. Never substitute for sound,
        // a composited graphic, high resolution inspection or delivery.
        if media!=Some(piece.source) && output.is_none() && delivery.is_none()
            && let Some((true, _, _, _, 0..=720, Some((chunks, _)))) = playback
            && let Some(slot) = chunks.get(&digest)
            && !slot.cancelled.load(Ordering::Acquire)
            && let Some((folder, old)) = slot.folder.get()
            && old.modified().is_ok() && stat.modified().ok() == old.modified().ok()
            && {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    (stat.dev(), stat.ino(), stat.ctime(), stat.ctime_nsec())
                        == (old.dev(), old.ino(), old.ctime(), old.ctime_nsec())
                }
                #[cfg(not(unix))]
                { true }
            }
            && pieces.iter().filter(|p| p.source == piece.source).all(|p| {
                let last = (p.offset + p.source_len.unwrap_or(p.len) - 1) as u64 / 240_000;
                p.lanes & 1 != 0 && last < slot.ready.load(Ordering::Acquire)
                    && folder.path().join(format!("part-{last:09}.mp4")).is_file()
            })
        {
            indexed.insert(piece.source, folder.path());
            continue;
        }
        if matches!(asset.format.as_str(), "WEBM" | "WEBP-ANIM" | "APNG" | "GIF") {
            sequential.insert(piece.source);
        }
        if let Some((_, id, old)) = paths.get(&piece.source) {
            if *id != digest || stat.modified().is_err() || stat.modified().ok() != old.modified().ok() {
                return Err("Timeline original changed.".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if (stat.dev(), stat.ino(), stat.ctime(), stat.ctime_nsec())
                    != (old.dev(), old.ino(), old.ctime(), old.ctime_nsec())
                {
                    return Err("Timeline original changed.".into());
                }
            }
            continue;
        }
        let path = scratch.path().join(format!("input{}", paths.len()));
        let mut input = File::open(&asset.path)
            .map_err(|_| "Cannot open timeline original.")?
            .take(bytes);
        let mut copy =
            tempfile::NamedTempFile::new_in(scratch.path()).map_err(|_| "Cannot stage timeline media.")?;
        let mut hash = Sha256::new();
        while input.limit() > 0 {
            check()?;
            let n = input
                .read(&mut buffer)
                .map_err(|_| "Cannot read timeline original.")?;
            if n == 0 {
                return Err("Timeline original truncated.".into());
            }
            hash.update(&buffer[..n]);
            copy.write_all(&buffer[..n])
                .map_err(|_| "Insufficient space for timeline media.")?;
        }
        if <[u8; 32]>::from(hash.finalize()) != digest {
            return Err("Timeline original changed.".into());
        }
        if asset.format == "WEBP-ANIM" {
            // Only derive frames after validating the complete original digest.
            let mut animation = tempfile::NamedTempFile::new_in(scratch.path())
                .map_err(|_| "Cannot stage animated WebP.")?;
            creator_probe::inspect_local(&asset.path, Some((copy.as_file(), animation.as_file_mut(), &ctx.cancelled)))?;
            copy = animation;
        }
        copy.persist_noclobber(&path)
            .map_err(|_| "Cannot finish staging timeline media.")?;
        paths.insert(piece.source, (path, digest, stat));
    }
    // CC-52.04. Only resolved, visible cuts and audible lanes participate.
    // The graph uses relative times. The presentation clock is absolute.
    if let Some((.., Some((_, sources)))) = playback {
        sources.borrow_mut().extend(pieces.iter().map(|piece| {
            let start = begin + piece.start;
            (start, start + piece.len, originals[&piece.source].clone())
        }));
    }
    let mut cmd = Command::new(tool("ffmpeg")?);
    cmd.args(["-nostdin", "-v", "error", "-filter_complex_threads"])
        .arg((threads / 3).clamp(1, 4).to_string());
    // CC-118. A private, fixed filename avoids interpolating media paths
    // into filter syntax. Only static model data goes in scratch storage.
    let stems=session.monitor_stems && lanes==2 && output.is_none() && delivery.is_none();
    if lanes&2!=0 && (stems || !session.acoustic.is_empty()) {
        let path=scratch.path().join("voice-v1.rnnn");
        if !path.is_file() {
            std::fs::write(path,creator_media::cc_041::VOICE_MODEL).map_err(|_|"Cannot stage the local speech model.")?;
        }
        cmd.current_dir(scratch.path());
    }
    let mut observed: Option<File> = None;
    let mut decode_threads = 1;
    if playback.is_some() && output.is_none() && lanes == 1 {
        // CC-40 / CC-52. Split the available playback team across independent
        // picture inputs. Keep the filter graph and sound producer responsive.
        let cursors = pieces.iter().filter(|p| p.lanes & 1 != 0).count().max(1);
        let reserve = (threads / 3).clamp(1, 4) + 1;
        decode_threads = (threads.saturating_sub(reserve) / cursors).clamp(1, 8);
    }
    if delivery.is_some() || (output.is_some() && !session.wait_scan) {
        cmd.args(["-nostats", "-stats_period", "0.2", "-progress", "pipe:1"]);
    }
    if let Some((profile, opts, encoder, device, _)) = delivery {
        if let Some(node) = device {
            cmd.arg("-vaapi_device").arg(node);
        }
        if encoder != opts.video_encoder(profile)? {
            // Budget the independent video cursors together. Audio inputs
            // stay single-threaded and the encoder owns its device queue.
            let cursors = pieces.iter().filter(|p| p.lanes & 1 != 0).count();
            decode_threads = (threads / (2 * cursors.max(1))).clamp(1, 4);
        }
    }
    let mut inputs = 0;
    let mut graph = Vec::new();
    // Absolute boundaries prevent rounding drift across fractional frame cuts.
    let frame = |ticks: i64| (ticks as u128 * u128::from(num)).div_ceil(48000 * u128::from(den));
    // Count padding in output frames from absolute boundaries. A seek
    // into an outgoing hold skips the decoded preroll without replaying it.
    let picture_clock = |p: &Splice| {
        let (len, at) = edge_holds.get(&(p.start, p.id, p.offset)).copied()
            .unwrap_or((p.len, p.start));
        let lead = frame(at.max(0)).saturating_sub(frame(p.start));
        let skip = if at < 0 { frame(len).saturating_sub(1) } else { 0 };
        // Sample at the actual first output instant after the cut. Restarting
        // each edit at phase zero shifts the source by up to one frame.
        let at = at.max(0) as u128;
        let phase = ((at * u128::from(num)).next_multiple_of(48_000 * u128::from(den))
            - at * u128::from(num)) * 15 / u128::from(num);
        (len, lead, skip, phase)
    };
    // CC-41. Index the already trimmed window once. Preserve the edit order
    // within each return, even for linked audio and picture occurrences.
    let mut routed = std::collections::BTreeMap::new();
    for piece in &pieces {
        if lanes & piece.lanes & 1 != 0 {
            routed.entry((1, 0)).or_insert_with(Vec::new).push(piece);
        }
        if audio && lanes & piece.lanes & 2 != 0 {
            routed.entry((2, piece.track.unwrap_or_default())).or_insert_with(Vec::new).push(piece);
        }
    }
    let tracks: Vec<_> = routed.keys().filter_map(|&(lane, track)| (lane == 2).then_some(track)).collect();
    let mut graphics: Vec<_> = pieces.iter().filter(|p| p.lanes == 4 && frame(p.start)<frame(p.start+p.len)).collect();
    // CC-92/93. Depth groups store Graphics tracks in back-to-front order.
    // Resolve the stack once, independent of the playback window.
    use creator_contracts::domain::{CameraMode,CameraCurve,CameraShape};
    let mut depths=std::collections::BTreeMap::new();
    for (&group,order) in &session.layouts_v1.parallax {
        for (slot,&track) in order.iter().enumerate(){depths.insert(track,(group,slot));}
    }
    graphics.sort_by_key(|p|{
        let track=p.track.unwrap_or_default();
        let layer=graphic_blends.get(&(p.start,p.id)).map_or(p.id,|entry|entry.1);
        depths.get(&track).map_or_else(||(session.poses.get(&layer).map_or(track as i64,|v|i64::from(v.z)),0),
            |&(group,slot)|(i64::from(group),slot))
    });
    // Compile the path once. Only the worker evaluates frame time. Keep the
    // original start even on a seek, a split, or a speed-adjusted occurrence.
    let mut cameras=Vec::new();
    if !session.wait_scan && lanes&1!=0 && !session.layouts_v1.camera.is_empty(){
        // A Focus return may continue past the selection, but cannot zoom
        // another clip or compete with the next authored camera. Resolve
        // against original occurrences, independent of the seek window.
        let mut starts=Vec::new();
        for (&id,paths) in &session.layouts_v1.camera {
            let Some(p)=occurrence(id) else {continue};
            for m in paths.iter().filter(|m|m.mode!=CameraMode::Parallax) {
                starts.push(((p.start-begin) as f64+(m.start-p.offset) as f64*p.len as f64
                    /p.source_len.unwrap_or(p.len) as f64)/48000.);
            }
        }
        starts.sort_by(f64::total_cmp);
        let mut camera_windows = BTreeSet::new();
        for clip in pieces.iter().filter(|p|p.lanes&5!=0){
            // Both decoder windows of a same-shot blend own one camera.
            if !camera_windows.insert((clip.id, clip.start, clip.len)) {continue}
            let Some(paths)=session.layouts_v1.camera.get(&clip.id) else {continue};
            let Some(p)=occurrence(clip.id) else {continue};
            let time=|s:i64|((p.start-begin) as f64+(s-p.offset) as f64*p.len as f64/p.source_len.unwrap_or(p.len) as f64)/48000.;
            for m in paths {
                check()?;
                if playback.is_some() && session.camera_targeting && m.mode!=CameraMode::Parallax {continue}
                let (a,b)=(time(m.start),time(m.end));
                let bounded_focus=m.mode==CameraMode::Focus && m.fit_highlight==Some(true);
                let b=if m.mode==CameraMode::Focus && !bounded_focus {
                    let next=starts.partition_point(|&t| t<=a);
                    (b+0.2).min((p.start+p.len-begin) as f64/48000.)
                        .min(starts.get(next).copied().unwrap_or(f64::INFINITY))
                }else{b};
                let lo=a.max(clip.start as f64/48000.).max((p.start-begin) as f64/48000.);
                let hi=b.min((clip.start+clip.len) as f64/48000.).min((p.start+p.len-begin) as f64/48000.);
                if lo>=hi {continue}
                let group=depths.get(&p.track.unwrap_or_default()).map(|d|(d.0,p.id));
                if m.mode==CameraMode::Parallax && group.is_none(){continue}
                let duration=b-a;
                let [cw,ch]=session.layouts_v1.size;
                let aspect=if m.scan_speed.is_some() {
                    if ch==0 {16./9.}else{f64::from(cw)/f64::from(ch)}
                }else{w as f64/h as f64};
                let plan=creator_graphics::cc_093::plan_live_pan(ctx,m,aspect)
                    .map_err(|_|"Cannot resolve the camera path.")?;
                let legs=plan.legs;
                let linear=m.curve==CameraCurve::Linear;
                let ease=|expr:String|if linear {expr}else{format!("(st(3,{expr});ld(3)*ld(3)*(3-2*ld(3)))")};
                let burns=m.mode==CameraMode::KenBurns;
                let ramp=match m.mode {
                    CameraMode::KenBurns=>duration*0.40,
                    CameraMode::Focus=>{
                        let hold=m.pause_ticks.unwrap_or(0) as f64/48000.;
                        let moving=if bounded_focus && hold<duration {duration-hold} else {duration};
                        0.4f64.min(moving*0.5)
                    }
                    CameraMode::Parallax=>duration*(0.20*(m.speed as f64/100.).sqrt()).min(0.35),
                };
                let gate=format!("gte(TIME,{lo:.10})*lt(TIME,{hi:.10})");
                let scan=m.scan_speed.is_some();
                let phase=if scan {"1".to_owned()}else{
                    ease(format!("clip(min(TIME-({a:.10}),{b:.10}-TIME)/{ramp:.10},0,1)"))
                };
                let fit = scan && m.fit_highlight == Some(true);
                // Legacy moves and speed-based scans keep their authored clocks.
                let (start,travel)=if scan {(a,if fit {duration} else {duration.min(plan.seconds)})}else if burns {
                    let fraction=if m.speed<=100 {1.-0.0016*m.speed as f64}else{84./m.speed as f64};
                    (a+duration*(1.-fraction)*0.5,duration*fraction)
                }else{
                    (a+ramp,(duration-2.*ramp)*(100./m.speed as f64).min(1.))
                };
                let progress=format!("clip((TIME-({start:.10}))/{travel:.10},0,1)");
                // Integrate the quintic velocity ramp at the visible ends
                // only. The effective area is 0.84, including both 16% ramps.
                let progress=if scan && let Some(ticks)=m.pause_ticks {
                    // Gate the existing distance clock on media time. Each leg
                    // starts after the preceding hold and clamps at its end
                    // until the next departure. Seeking needs no frame history.
                    let mut hold=ticks as f64/48000.;
                    let mut path_travel=plan.travel_seconds;
                    if fit {
                        let total_hold = hold * plan.anchors.len() as f64;
                        if total_hold < duration {
                            path_travel = duration - total_hold;
                        } else {
                            // A later retime can shrink an already applied interval.
                            // Scale the entire schedule if the original holds fill it.
                            let scale = duration / plan.seconds;
                            hold *= scale;
                            path_travel *= scale;
                        }
                    }
                    let mut clock=Vec::with_capacity(plan.anchors.len());
                    for (i,pair) in plan.anchors.windows(2).enumerate() {
                        let span=pair[1]-pair[0];
                        if span<=0. {continue}
                        let depart=pair[0]*path_travel+(i+1) as f64*hold;
                        if !fit && depart>=travel && !clock.is_empty(){break}
                        let dt=span*path_travel;
                        clock.push((depart+dt,format!("(st(5,{:.15});st(6,{span:.15});clip((ld(4)-{depart:.15})/{dt:.15},0,1))",pair[0])));
                    }
                    while clock.len()>1 {
                        clock=clock.chunks(2).map(|pair|if let [left,right]=pair{
                            (right.0,format!("if(lt(ld(4),{:.15}),{},{})",left.0,left.1,right.1))
                        }else{pair[0].clone()}).collect();
                    }
                    let leg=&clock.first().ok_or("Cannot time the camera path.")?.1;
                    let ease=if linear {"ld(3)"}else{
                        "(st(1,min(ld(3),1-ld(3))/0.16);st(1,0.16*pow(ld(1),4)*(2.5+ld(1)*(ld(1)-3))/0.84);if(lt(ld(3),0.16),ld(1),if(gt(ld(3),0.84),1-ld(1),(ld(3)-0.08)/0.84)))"
                    };
                    format!("(st(4,TIME-({start:.10}));st(3,{leg});ld(5)+ld(6)*{ease})")
                }else if scan {
                    let portion=if fit {1.} else {travel/plan.seconds};
                    if linear {format!("({portion:.15}*{progress})")}else{
                        format!("(st(3,{progress});st(1,min(ld(3),1-ld(3))/0.16);st(1,0.16*pow(ld(1),4)*(2.5+ld(1)*(ld(1)-3))/0.84);{portion:.15}*if(lt(ld(3),0.16),ld(1),if(gt(ld(3),0.84),1-ld(1),(ld(3)-0.08)/0.84)))")
                    }
                }else if burns && !linear {
                    format!("(st(3,{progress});if(lt(ld(3),0.16),ld(3)*ld(3)/0.2688,if(gt(ld(3),0.84),1-(1-ld(3))*(1-ld(3))/0.2688,(ld(3)-0.08)/0.84)))")
                }else if m.curve==CameraCurve::Spline {ease(progress)}else{progress};
                // The interval's end is exclusive. Sample the final pose on
                // its last frame, even with a zero or sub-frame final hold.
                let progress = if fit {
                    let last_frame = b - f64::from(den) / f64::from(num);
                    format!("if(gte(TIME,{last_frame:.15}),1,{progress})")
                } else {
                    progress
                };
                let axis=|vertical:bool|{
                    if m.mode==CameraMode::Focus {
                        return format!("{:.10}",m.points[0][usize::from(vertical)] as f64/10000.);
                    }
                    let mut terms=Vec::new();
                    for &(start,end,x,y) in &legs{
                        // perspective parses each active expression per frame.
                        // Exclude unreachable route segments from fixed cuts.
                        if scan && !fit && start>=travel/plan.travel_seconds && !terms.is_empty(){break}
                        let [a,b,c,d]=if vertical {y}else{x};
                        let u=format!("(ld(0)-{start:.12})/{:.12}",end-start);
                        let u=if !burns && m.curve==CameraCurve::Smooth{ease(u)}else{u};
                        let term=if b==0. && c==0. && d==0.{format!("{a:.10}")}
                            else if c==0. && d==0.{format!("({a:.10}+({b:.10})*{u})")}
                            else{format!("(st(1,{u});{a:.10}+ld(1)*(({b:.10})+ld(1)*(({c:.10})+ld(1)*({d:.10}))))")};
                        terms.push((end,term));
                    }
                    // Balanced conditionals keep long paths below parser limits.
                    while terms.len()>1 {
                        terms=terms.chunks(2).map(|pair|if let [left,right]=pair{
                            (right.0,format!("if(lt(ld(0),{:.12}),{},{})",left.0,left.1,right.1))
                        }else{pair[0].clone()}).collect();
                    }
                    format!("(st(0,{progress});clip({},0,1))",terms[0].1)
                };
                cameras.push((m,group,a,b,lo,hi,gate,phase,[axis(false),axis(true)],ramp));
            }
        }
    }
    let mut framing=format!("scale={w}:{h}:force_original_aspect_ratio=decrease:force_divisible_by=2:out_color_matrix=bt709:out_range=tv,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1,format=yuv420p");
    if let Some(f)=backdrop {
        if f.fill {framing=format!("scale={w}:{h}:force_original_aspect_ratio=increase:force_divisible_by=2:out_color_matrix=bt709:out_range=tv,crop={w}:{h},setsar=1,format=yuv420p");}
        if f.crop!=[0;4] {
            let [l,t,r,b]=f.crop;
            framing=format!("crop=iw*{}/100:ih*{}/100:iw*{l}/100:ih*{t}/100:exact=1,{framing}",100-l-r,100-t-b);
        }
    }
    // CC-41. Resolve named subroles once per graph, using the same stable
    // row IDs as the editor. Only a Narration assignment can feed the key.
    let mut buses=std::collections::BTreeMap::new();
    for &(id,_,kind) in session.rows.iter().filter(|r|r.0>=2) {
        let track=(id-2) as u32;
        buses.insert(track,session.buses.get(&track).map_or((kind,false),|(role,clean)|(role.as_str(),*clean)));
    }
    // CC-89. Video and Graphics use the same transition, phase and output
    // clock. An alpha pair is a temporary layer over the untouched scene.
    let blend_side = |graph: &mut Vec<String>, t:&Transition, from:i64, count:u128,
                      filter:&str, inputs:usize, outgoing:&mut Option<String>,
                      part:&str, alpha:bool| -> Result<(),String> {
        let label=format!("[scene_{inputs}]");
        // xfade accepts at most 60 seconds. Compress only its time
        // base for longer ranges and restore the frame clock below.
        let scale=((t.end-t.start-1)/(60*48000)+1) as f64;
        let native=matches!(t.style,CrossFade|Dissolve|Iris|Wipe|Passing|WhipPan|RadialWipe|Pixelate|Slide|Stretch|RandomDissolve);
        let format=if alpha {"yuva444p"}else if native {"yuv444p"}else{"yuv420p"};
        graph.push(format!("{filter},trim=end_frame={count},settb={den}/({num}*{scale}),setpts=N,format={format}{label}"));
        let Some(first)=outgoing.take() else {
            *outgoing=Some(label);
            return Ok(());
        };
        let length=(t.end-t.start) as f64 / (48000.*scale);
        let elapsed=((begin-t.start) as f64 / 48000. + frame(from) as f64 * f64::from(den)/f64::from(num)).max(0.)/scale;
        let cut=(t.cut-t.start) as f64/(t.end-t.start) as f64;
        let target=if alpha {"yuva420p"} else {"yuv420p"};
        let finish=format!("trim=end_frame={count},format={target},settb={den}/{num},setpts=N{part}");
        let progress=format!("clip((t+{elapsed:.9})/{length:.9},0,1)");
        // Compute the layout once per frame. swscale and overlay
        // handle the pixel loops in the original 4:2:0 format.
        if t.style==PictureArrange {
            graph.push(format!("{first}split[back{inputs}][left{inputs}]"));
            graph.push(format!("[left{inputs}]scale=w='max(2,2*ceil(iw*(1-{progress})/2))':h=ih:eval=frame:flags=bilinear,setsar=1[small{inputs}]"));
            graph.push(format!("{label}scale=w='max(2,2*floor(iw*{progress}/2))':h=ih:eval=frame:flags=bilinear,setsar=1[right{inputs}]"));
            graph.push(format!("[back{inputs}][small{inputs}]overlay=0:0:shortest=1[placed{inputs}]"));
            graph.push(format!("[placed{inputs}][right{inputs}]overlay=x='main_w-overlay_w':y=0:shortest=1:enable='gt(t+{elapsed:.9},0)',{finish}"));
        } else if t.style==PictureInPicture {
            let factor=format!("(0.22+0.78*{progress})");
            graph.push(format!("{label}scale=w='max(2,2*round(iw*{factor}/2))':h='max(2,2*round(ih*{factor}/2))':eval=frame:flags=bilinear,setsar=1[inset{inputs}]"));
            graph.push(format!("{first}[inset{inputs}]overlay=x='main_w*0.08*(1-{progress})':y='main_h*0.1*(1-{progress})':shortest=1,{finish}"));
        } else if !alpha && matches!(t.style,MatchCut|JCut|LCut) {
            let boundary=match t.style {JCut=>(1.+cut)*0.5,LCut=>cut*0.5,_=>0.5};
            graph.push(format!("{first}{label}overlay=shortest=1:enable='gte({progress},{boundary:.9})',{finish}"));
        } else if native {
            let mode=match t.style {
            CrossFade=>"fade",
            Dissolve=>"distance",
            Iris=>"circleopen",
            Wipe=>"wiperight",
            Passing=>"hlwind",
            WhipPan=>"hblur",
            RadialWipe=>"radial",
            Pixelate=>"pixelize",
            Slide=>"slideleft",
            Stretch=>"squeezeh",
            RandomDissolve=>"dissolve",
            _=>return Err("Invalid transition pair.".into())
            };
            graph.push(format!("{first}{label}xfade=transition={mode}:duration={length:.9}:offset=-{elapsed:.9},{finish}"));
        } else {
            // Evaluate one alpha mask, never three expressions per
            // output pixel. Only the monitor downsamples the mask.
            let threshold=match t.style {
            MatchCut=>"0.5",
            TriangleWipe=>"abs(Y/H-0.5)-abs(X/W-0.5)+0.5",
            VWipe=>"(Y/H+abs(X/W-0.5)*2)/2",
            SawtoothWipe=>"(X/W+0.12*abs(mod(Y/H*12,2)-1))/1.12",
            SpecialWipe=>"2*max(abs(X/W-0.5),abs(Y/H-0.5))",
            ArrowheadWipe=>"min(1,max(0.001,0.5-Y/H*0.5+abs(X/W-0.5)*1.6))",
            ShapeWipe=>"hypot(X/W-0.5,Y/H-0.5)*cos(mod(atan2(Y/H-0.5,X/W-0.5)+7.54,1.256637)-0.628319)*1.4",
            MatrixWipe=>"(floor(Y/H*8)+if(mod(floor(Y/H*8),2),1-X/W,X/W))/8",
            WaterfallWipe=>"(floor(X/W*10)+if(mod(floor(X/W*10),2),1-Y/H,Y/H))/10",
            JpegImageWipe=>"(X/W+0.16*mod(abs(sin(floor(X/8)*12.9898+floor(Y/8)*78.233)*43758.5453),1))/1.16",
            CheckerBoard=>"(mod(floor(X/W*12)+floor(Y/H*8),2)+mod(X/W*12,1))/2",
            ChromaKeyColor=>"min(1,hypot(cb(X,Y)-54,cr(X,Y)-34)/270)",
            NonRed=>"cr(X,Y)/255",
            Luminance=>"lum(X,Y)/255",
            Hue=>"(atan2(cr(X,Y)-128,cb(X,Y)-128)+PI)/(2*PI)",
            _=>return Err("Invalid transition mask.".into())
            };
            let (mw,mh)=if playback.is_some() {(w.min(224),h.min(126))}else{(w,h)};
            let threshold=threshold.replace("X/8",&format!("X*{w}/W/8")).replace("Y/8",&format!("Y*{h}/H/8"));
            graph.push(format!("{first}split[back{inputs}][key{inputs}]"));
            graph.push(format!("[key{inputs}]scale={mw}:{mh},format=yuv444p,geq=lum='if(lte({threshold},(T+{elapsed:.9})/{length:.9}),255,0)':cb=128:cr=128:interpolation=nearest,extractplanes=y,scale={w}:{h}:flags=bilinear[alpha{inputs}]"));
            if alpha {
                // Use the same reveal for color and opacity. Never overwrite
                // the source alpha with the wipe mask on a transparent layer.
                graph.push(format!("[alpha{inputs}]split[gray{inputs}][opacity{inputs}];[gray{inputs}]format=gbrp[rgb{inputs}];[rgb{inputs}][opacity{inputs}]alphamerge,format=gbrap[mask{inputs}]"));
                graph.push(format!("[back{inputs}]format=gbrap[out{inputs}];{label}format=gbrap[in{inputs}];[out{inputs}][in{inputs}][mask{inputs}]maskedmerge,{finish}"));
            } else {
                graph.push(format!("{label}[alpha{inputs}]alphamerge[fg{inputs}]"));
                graph.push(format!("[back{inputs}][fg{inputs}]overlay=shortest=1,{finish}"));
            }
        }
        Ok(())
    };
    let mut mix = Vec::new();
    for (mask, kind, track) in [(1, "v", 0)].into_iter().chain(
        tracks
            .iter()
            .copied()
            .chain(tracks.is_empty().then_some(0))
            .map(|t| (2, "a", t)),
    ) {
        if lanes & mask == 0 {
            continue;
        }
        if mask == 2 && !audio {
            continue;
        }
        let mut cursor = 0;
        let mut parts = Vec::new();
        let mut outgoing:Option<String>=None;
        for piece in routed.get(&(mask, track)).into_iter().flatten().copied()
            .map(Some)
            .chain([None])
        {
            let start = piece.map_or(duration, |p| p.start);
            for (from, to, segment) in [
                (cursor, start, None),
                (start, piece.map_or(duration, |p| p.start + p.len), piece),
            ] {
                if from >= to {
                    continue;
                }
                cursor = to;
                let count = frame(to) - frame(from);
                if mask == 1 && count == 0 {
                    continue;
                }
                let mut filter = if let Some(p) = segment {
                    // Independent demux cursors keep a long uncut sound bed
                    // from queuing the remainder of an unrelated video cut.
                    // Observe the first sequential preroll through a duplicate
                    // of the staged input descriptor. The decoder alone moves it.
                    // CC-118. The tracker can replay this command for a long
                    // preview. Give each decoder its own source file offset.
                    let watch = !stems && output.is_none() && playback.is_some() && observed.is_none()
                        && sequential.contains(&p.source) && p.offset > 0;
                    let source_len = p.source_len.unwrap_or(p.len);
                    let shard = indexed.get(&p.source);
                    let offset = if shard.is_some() { p.offset % 240_000 } else { p.offset };
                    let from_head = sequential.contains(&p.source) || shard.is_some();
                    // Retain the picture already on screen at a non-keyframe
                    // cut. Input seeking otherwise discards it and rebases the
                    // following picture to the start of every interval.
                    let preroll = if mask == 1 && !from_head {p.offset.min(4800)} else {0};
                    cmd.arg("-threads").arg(if mask == 1 { decode_threads } else { 1 }.to_string());
                    if let Some(dir) = shard {
                        // Start the demuxer at the actual five-second file. Seeking
                        // in a whole-project concat list can fall back to its head.
                        let first = p.offset / 240_000;
                        let last = (p.offset + source_len - 1) / 240_000;
                        let mut list = String::new();
                        for i in first..=last {
                            check()?;
                            list.push_str(&format!("file part-{i:09}.mp4\n"));
                        }
                        let path = dir.join(format!("monitor-{inputs}.ffconcat"));
                        std::fs::write(&path, list).map_err(|_| "Cannot prepare preview shards.")?;
                        cmd.args(["-protocol_whitelist", "file", "-f", "concat", "-safe", "1", "-t"])
                            .arg(format!("{:.9}", (offset + source_len.max(1600)) as f64 / 48000.))
                            .arg("-i").arg(path);
                    } else {
                        cmd.args([
                            "-protocol_whitelist",
                            if watch { "fd" } else { "file" },
                            "-format_whitelist",
                            creator_probe::DEMUXERS,
                        ]);
                        // A WebM cue can skip the only VP8 keyframe. Decode from
                        // the head and select on the original clock, including cuts
                        // in gaps between variable-rate pictures and animated frames.
                        if !from_head {
                            cmd.arg("-ss").arg(format!("{:.9}", (p.offset-preroll) as f64 / 48000.));
                        }
                        let limit = if from_head { p.offset + source_len } else { source_len + preroll };
                        cmd.arg("-t")
                        .arg(format!("{:.9}", limit as f64 / 48000.))
                        .arg(if mask == 1 { "-an" } else { "-vn" })
                        .arg("-i");
                        if watch {
                            observed = Some(File::open(&paths[&p.source].0).map_err(|_| "Cannot read staged input.")?);
                            cmd.arg("fd:");
                        } else {
                            cmd.arg(&paths[&p.source].0);
                        }
                    }
                    let label = format!("[{inputs}:{kind}:0]");
                    inputs += 1;
                    // CC-87. Both the monitor and final delivery use original
                    // samples. Scale presentation timestamps before frame sampling.
                    if mask == 1 {
                        let (visible, lead, skip, phase) = picture_clock(p);
                        let origin = if from_head {offset} else {preroll};
                        let timing = if visible == source_len {String::new()} else {format!("*{visible}/{source_len}")};
                        // One sample grid for the monitor and all encoders.
                        // Extend a short decode by holding its edge, never by
                        // changing speed or letting later cuts start early.
                        format!(
                            "{label}settb=1/720000,setpts=(PTS-{origin}*15){timing}-{phase},fps={num}/{den}:start_time=0:round=up:eof_action=pass,{framing},tpad=start_mode=clone:start={lead}:stop_mode=clone:stop=-1,trim=start_frame={skip}:end_frame={},setpts=N",skip+count
                        )
                    } else {
                        let start = if from_head { format!("atrim=start_sample={},", p.offset) } else { String::new() };
                        // Keep each pitch-preserving stage in the 0.5–2 range.
                        // The final sample trim below removes filter tail drift.
                        let tempo = if p.source_len.is_some() {
                            let speed = source_len as f64 / p.len as f64;
                            if !(0.5..=2.0).contains(&speed) {
                                let stage = speed.sqrt();
                                format!(",atempo={stage:.12},atempo={stage:.12}")
                            } else {
                                format!(",atempo={speed:.12}")
                            }
                        } else { String::new() };
                        let clean = if session.trade_show.contains_key(&p.source) {
                            format!(",{}", creator_media::cc_041::TRADE_SHOW_FILTER)
                        } else {
                            String::new()
                        };
                        let rumble=if buses.get(&track).is_some_and(|v|v.1) {",highpass=f=80"}else{""};
                        let mix = p.mix.unwrap_or_default();
                        let level = if mix.muted || (solo && !mix.solo) { 0. }
                            else { f64::from(p.gain.unwrap_or(100)) / 100. };
                        let mut audio = format!(
                            "{label}aresample=48000,{start}aformat=sample_fmts=fltp:channel_layouts=stereo,asetpts=PTS-STARTPTS{clean}{rumble}{tempo},volume={level:.2}"
                        );
                        // CC-119.06. This graph is shared by timeline audio and
                        // final delivery. Skip per-sample evaluation at unity.
                        if level > 0. && (mix.pan != 0 || mix.envelope.is_some()) {
                            let mut scale = String::new();
                            if let Some(f) = mix.envelope {
                                let x = format!("(({}+n*{source_len}/{})*{}/{})",
                                    p.offset - f.offset, p.len, f.duration, f.span);
                                if f.fade_in > 0 { scale.push_str(&format!("*clip({x}/{},0,1)", f.fade_in)); }
                                if f.fade_out > 0 { scale.push_str(&format!("*clip(({}-{x})/{},0,1)", f.duration, f.fade_out)); }
                            }
                            let left = 100 - mix.pan.max(0);
                            let right = 100 + mix.pan.min(0);
                            audio.push_str(&format!(",aeval='val(0)*{left}/100{scale}|val(1)*{right}/100{scale}':c=stereo,aformat=sample_fmts=fltp:channel_layouts=stereo"));
                        }
                        audio.push_str(",apad");
                        audio
                    }
                } else if mask == 1 {
                    format!("color=black:s={w}x{h}:r={num}/{den},format=yuv420p")
                } else {
                    "anullsrc=r=48000:cl=stereo,aformat=sample_fmts=fltp".into()
                };
                // CC-118 / NEA-06,07. One separation graph for audition and
                // delivery. Four stereo pairs sum to the original. Frequencies
                // characterize the residual only, never a speaker identity.
                if mask==2 && segment.is_none() && stems {
                    filter="anullsrc=r=48000:cl=hexadecagonal,aformat=sample_fmts=fltp".into();
                }
                if mask==2 && let Some(p)=segment {
                    let span=p.source_len.unwrap_or(p.len);
                    let edits:Vec<_>=session.acoustic.iter().filter(|e|e.clip==p.id
                        && e.start<p.offset+span && e.end>p.offset).collect();
                    if stems || !edits.is_empty() {
                        let n=p.len;
                        let key=format!("ast{inputs}");
                        // Pad and flush one recurrent block. Align the estimate
                        // before subtraction so Removed never contains a dry echo.
                        graph.push(format!("{filter},atrim=end_sample={n},asetpts=N/SR/TB,asplit=2[{key}dry][{key}net]"));
                        graph.push(format!("[{key}net]apad=pad_len=960,arnndn=m=voice-v1.rnnn,atrim=start_sample=480:end_sample={},asetpts=N/SR/TB,asplit=2[{key}voice][{key}sub]",n+480));
                        graph.push(format!("[{key}dry][{key}sub]amix=inputs=2:weights='1 -1':normalize=0:duration=first,asplit=3[{key}bed][{key}l][{key}h]"));
                        graph.push(format!("[{key}l]lowpass=f=160:p=2,asplit=2[{key}low][{key}ls]"));
                        graph.push(format!("[{key}h]highpass=f=5500:p=2,asplit=2[{key}high][{key}hs]"));
                        graph.push(format!("[{key}bed][{key}ls][{key}hs]amix=inputs=3:weights='1 -1 -1':normalize=0:duration=first[{key}mid]"));
                        // Explicit channel mapping avoids amerge's layout guessing.
                        // CC-118. The four low-pass taps and their differences
                        // telescope back to the unmodified voice at unity. Keep
                        // original channels 0..7 for legacy edits and bypass.
                        let detailed=stems || edits.iter().any(|e|e.bands.is_some());
                        if detailed {
                            graph.push(format!("[{key}voice]asplit=5[{key}v][{key}a][{key}b][{key}c][{key}d]"));
                            for (id,f) in [("a",320),("b",800),("c",1800),("d",3600)] {
                                graph.push(format!("[{key}{id}]lowpass=f={f}:p=1[{key}{id}lp]"));
                            }
                            filter=format!("[{key}v][{key}mid][{key}low][{key}high][{key}alp][{key}blp][{key}clp][{key}dlp]join=inputs=8:channel_layout=hexadecagonal:map=0.0-FL|0.1-FR|1.0-FC|1.1-BL|2.0-BR|2.1-BC|3.0-SL|3.1-SR|4.0-TFL|4.1-TFC|5.0-TFR|5.1-TBL|6.0-TBC|6.1-TBR|7.0-WL|7.1-WR");
                        } else {
                        filter=format!("[{key}voice][{key}mid][{key}low][{key}high]join=inputs=4:channel_layout=7.1:map=0.0-FL|0.1-FR|1.0-FC|1.1-LFE|2.0-BL|2.1-BR|3.0-SL|3.1-SR");
                        }
                        if !stems {
                            // Evaluate against the occurrence's source clock,
                            // including partial seeks and constant speed edits.
                            let sample=|x:i64| (i128::from((x-p.offset).clamp(0,span))*i128::from(n)/i128::from(span)) as i64;
                            let channel=|c:usize| {
                                // Balance the interval lookup so a long series of
                                // separate selections doesn't create a deep parser
                                // stack or scan the entire edit list per sample.
                                let dry=format!("val({c})+val({})+val({})+val({})",c+2,c+4,c+6);
                                let mut intervals=Vec::new();
                                let mut cursor=0;
                                for e in &edits {
                                    let (lo,hi)=(sample(e.start),sample(e.end));
                                    if hi<=lo {continue;}
                                    if cursor<lo {intervals.push((cursor,dry.clone()));}
                                    let mut gains=e.gains;
                                    if c==1 && let Some(right)=e.right_speech {gains[0]=right;}
                                    let mut weights=[0i16;8];
                                    for i in 0..4 { weights[i]=i16::from(gains[i]); }
                                    if let Some(b)=e.bands {
                                        // Voice high remainder, background, rumble, air,
                                        // then successive differences of low-pass taps.
                                        for i in 0..4 { weights[i]=i16::from(b[2*i+c]); }
                                        for i in 4..8 {
                                            weights[i]=i16::from(b[2*i+c])-i16::from(b[2*((i+1)%8)+c]);
                                        }
                                    }
                                    let mut mix=String::from("0");
                                    for (i,&g) in weights.iter().enumerate() {
                                        if g!=0 {mix.push_str(&format!("{:+}*val({})",f64::from(g)/100.,2*i+c));}
                                    }
                                    intervals.push((lo,mix));
                                    cursor=hi;
                                }
                                if cursor<n {intervals.push((cursor,dry.clone()));}
                                while intervals.len()>1 {
                                    let mut pairs=intervals.into_iter();
                                    intervals=Vec::new();
                                    while let Some((lo,left))=pairs.next() {
                                        let expr=if let Some((split,right))=pairs.next() {
                                            format!("if(lt(n,{split}),{left},{right})")
                                        } else {left};
                                        intervals.push((lo,expr));
                                    }
                                }
                                intervals.pop().map_or(dry,|(_,expr)|expr)
                            };
                            filter.push_str(&format!(",aeval='{}|{}':c=stereo,aformat=sample_fmts=fltp:channel_layouts=stereo",channel(0),channel(1)));
                        }
                    }
                }
                // CC-92. Shared preview/export path. Reconstruct the camera
                // clock even for a seek into a trimmed or retimed child.
                if mask==1 && let Some(p)=segment && let Some(&(lo,hi,[l,t,r,b],zoom,smooth))=session.focus.get(&p.id) {
                    use creator_contracts::domain::{Point,Rect,Selection,TimeSpan,Timestamp,Rate};
                    let at=|ticks|Timestamp{ticks,rate:Rate{numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap()}};
                    let a=source(p.source).filter(|a|a.width>0 && a.height>0).ok_or("Missing camera source.")?;
                    let aspect=a.width as f32*h as f32/(a.height as f32*w as f32);
                    let (sx,sy)=(aspect.min(1.),aspect.recip().min(1.));
                    let path=creator_graphics::cc_092::focus_selected_region(&Default::default(),
                        &Selection::Range(TimeSpan{start:at(lo),end_exclusive:at(hi)}),
                        Rect{origin:Point{x:(1.-sx)*0.5+sx*l as f32/10000.,y:(1.-sy)*0.5+sy*t as f32/10000.},width:sx*(r-l) as f32/10000.,height:sy*(b-t) as f32/10000.},
                        zoom as f32/100.).map_err(|_|"Invalid focus target.")?;
                    let (enter,crop)=&path.keyframes[1];
                    let ramp=enter.ticks-lo;
                    let owner=occurrence(p.id).ok_or("Missing focus occurrence.")?;
                    let delta=owner.offset-lo;
                    let total=hi-lo;
                    let span=owner.source_len.unwrap_or(owner.len);
                    let time=format!("({delta}+({}+({}+on)*48000*{den}/{num})*{span}/{})",begin-owner.start,frame(from),owner.len);
                    let u=format!("clip(min({time},{total}-{time})/{ramp},0,1)");
                    let phase=if smooth {format!("st(0,{u});ld(0)*ld(0)*(3-2*ld(0))")} else {u};
                    let shrink=1.-crop.width;
                    if shrink>0.00001 {
                        let (cx,cy)=(crop.origin.x/shrink,crop.origin.y/shrink);
                        filter.push_str(&format!(",zoompan=z='1/(1-{shrink:.9}*({phase}))':x='(iw-iw/zoom)*{cx:.9}':y='(ih-ih/zoom)*{cy:.9}':d=1:s={w}x{h}:fps={num}/{den},setsar=1"));
                    }
                }
                // Both sides share the same [from,to). Only their combined
                // output joins the timeline. Negative offsets retain the phase
                // when a paused seek lands partway through a transition.
                if mask==1 && segment.is_some() && let Some(t)=blends.get(&from) {
                    let part=format!("[v0_{}]",parts.len());
                    blend_side(&mut graph,t,from,count,&filter,inputs,&mut outgoing,&part,false)?;
                    if outgoing.is_none() { parts.push(part); }
                    continue;
                }
                let part = format!("[{kind}{track}_{}]", parts.len());
                graph.push(if mask == 1 {
                    format!("{filter},trim=end_frame={count},setpts=PTS-STARTPTS{part}")
                } else {
                    format!(
                        "{filter},atrim=end_sample={},asetpts=PTS-STARTPTS{part}",
                        to - from
                    )
                });
                parts.push(part);
            }
        }
        let tail = if mask == 1 {
            let label = if backdrop.is_some(){"picture"}else if !graphics.is_empty() { "base0" } else if fades.is_empty() { "video" } else { "scene" };
            if outgoing.is_some() {return Err("Missing transition input.".into());}
            format!("v=1:a=0,settb={den}/{num},setpts=N[{label}]")
        } else {
            let label = format!("[mix{track}]");
            mix.push(label.clone());
            format!("v=0:a=1,asetpts=N/SR/TB{label}")
        };
        graph.push(format!("{}concat=n={}:{}", parts.concat(), parts.len(), tail));
    }
    if let Some(f)=backdrop {
        let input=if let Some(id)=media{
            let asset=source(id).ok_or("Reconnect background media.")?;
            let path=&paths.get(&id).ok_or("Background not staged.")?.0;
            cmd.args(["-threads","1","-protocol_whitelist","file"]);
            if asset.duration_ms>0 {
                cmd.args(["-stream_loop","-1","-ss"]).arg(format!("{:.9}",begin as f64/48000.%(asset.duration_ms as f64/1000.)));
                cmd.arg("-i").arg(path);
            }else{
                let raw=path.with_extension("rgba");
                if !raw.exists(){
                    let info=creator_probe::MediaInfo{width:asset.width,height:asset.height,duration_ms:0,format:asset.format.clone(),streams:Vec::new()};
                    let pixels=creator_probe::decode_still(&mut File::open(path).map_err(|_|"Missing wallpaper.")?,&info,&ctx.cancelled)?;
                    let mut staged=tempfile::NamedTempFile::new_in(scratch.path()).map_err(|_|"Cannot stage wallpaper.")?;
                    staged.write_all(&pixels).map_err(|_|"Cannot stage wallpaper.")?;
                    staged.persist_noclobber(&raw).map_err(|_|"Cannot cache wallpaper.")?;
                }
                cmd.args(["-framerate",&format!("{num}/{den}"),"-f","rawvideo","-pixel_format","rgba","-video_size"]).arg(format!("{}x{}",asset.width,asset.height)).arg("-i").arg(raw);
            }
            inputs+=1;Some((inputs-1,asset.duration_ms>0))
        }else{None};
        let output=if !graphics.is_empty(){"base0"}else if fades.is_empty(){"video"}else{"scene"};
        graph.push(creator_graphics::cc_101::style_background_frame(ctx,f,w,h,&format!("{num}/{den}"),frame(duration),input,output)
            .map_err(|_|"Cannot resolve the background frame.")?);
    }
    // CC-84/85. Decode verified stills with the bounded image reader once
    // per preview workspace. Only raw pixels reach the overlay filter.
    let mut outgoing = None;
    for (i, piece) in graphics.iter().enumerate() {
        check()?;
        let asset = source(piece.source).ok_or("Missing graphic.")?;
        let original = &paths[&piece.source].0;
        // CC-95. Translate the same normalized rest pose into output pixels.
        let mut pose=session.poses.get(&piece.id).map(|item|item.rect);
        if pose.is_none() && let Some((_,x,y,z,_))=session.scene_placements.get(&piece.id) {
            let scale=*z as f32/100.;
            pose=Some([(1.-scale)*0.5+*x as f32/100.,(1.-scale)*0.5+*y as f32/100.,scale,scale]);
        }
        let [left,top,width,height]=pose.unwrap_or([0.,0.,1.,1.]);
        let (cx,cy)=(left+width/2.,top+height/2.);
        let (aw,ah)=(((w as f32*width*0.5).round() as u32).max(1)*2,((h as f32*height*0.5).round() as u32).max(1)*2);
        let mut x_expr=cx.to_string();
        let mut y_expr=cy.to_string();
        let mut fx=String::new();
        let mut scale_expr=String::new();
        if let Some(item)=session.poses.get(&piece.id) {
            if item.transparency>0 {fx.push_str(&format!(",lut=a=val*{}/100",100-item.transparency));}
            let [left,top,right,bottom]=item.crop;
            if item.crop!=[0;4] {
                fx.push_str(&format!(",crop=iw*{}/100:ih*{}/100:iw*{left}/100:ih*{top}/100:exact=1",100-left-right,100-top-bottom));
            }
            if item.degrees!=0 {
                let a=(item.degrees as f64).to_radians();
                fx.push_str(&format!(",rotate={a}:ow=rotw({a}):oh=roth({a}):c=black@0"));
            }
            if let Some((parent,[x,y,k]))=item.recording
                && let Some(p)=occurrence(parent)
                && let Some(&(lo,hi,[l,t,r,b],zoom,smooth))=session.focus.get(&parent) {
                    use creator_contracts::domain::{Point,Rect,Selection,TimeSpan,Timestamp,Rate};
                    let at=|ticks|Timestamp{ticks,rate:Rate{numerator:48000.try_into().unwrap(),denominator:1.try_into().unwrap()}};
                    let a=source(p.source).filter(|a|a.width>0 && a.height>0).ok_or("Missing camera source.")?;
                    let aspect=a.width as f32*h as f32/(a.height as f32*w as f32);
                    let (sx,sy)=(aspect.min(1.),aspect.recip().min(1.));
                    let path=creator_graphics::cc_092::focus_selected_region(&Default::default(),
                        &Selection::Range(TimeSpan{start:at(lo),end_exclusive:at(hi)}),
                        Rect{origin:Point{x:(1.-sx)*0.5+sx*l as f32/10000.,y:(1.-sy)*0.5+sy*t as f32/10000.},width:sx*(r-l) as f32/10000.,height:sy*(b-t) as f32/10000.},
                        zoom as f32/100.).map_err(|_|"Invalid focus target.")?;
                    let (enter,crop)=&path.keyframes[1];
                    let ramp=enter.ticks-lo;

                    let time=format!("({}+((t*48000+{begin})-{})*{}/{})",p.offset,p.start,p.source_len.unwrap_or(p.len),p.len);
                    let u=format!("clip(min({time}-{lo},{hi}-{time})/{ramp},0,1)*between({begin}+48000*t,{},{})",p.start,p.start+p.len-1);
                    let f=if smooth{format!("(({u})*({u})*(3-2*({u})))")}else{format!("({u})")};
                    let extent=format!("(1-{}*{f})",1.-crop.width);
                    x_expr=format!("({}-{}*{f})/{extent}",x+k*cx,crop.origin.x);
                    y_expr=format!("({}-{}*{f})/{extent}",y+k*cy,crop.origin.y);
                    scale_expr=format!("{k}/{extent}");
            }
        }
        // CC-96/97. Crop and rotation are constant over an occurrence. For
        // stills, loop the transformed pixels only for time-varying effects.
        let static_end=fx.len();
        if let Some(item)=session.poses.get(&piece.id) && item.motion.is_some()
            && let Some(original)=occurrence(piece.id) {
            creator_graphics::cc_097::animate_overlay_phases(ctx,item,original.start-begin,original.len,
                &mut x_expr,&mut y_expr,&mut scale_expr,&mut fx).map_err(|_|"Cannot evaluate overlay motion.")?;
        }
        // Parallax uses one clock for both axes and scale. Keep each
        // alpha layer independent until the existing compositor blends it.
        let layer=depths.get(&piece.track.unwrap_or_default());
        for (m,group,_,_,_,_,gate,phase,axes,_) in &cameras {
            let (Some(&(stack,index)),Some((owner,id)))=(layer,group) else{continue};
            if m.mode!=CameraMode::Parallax || stack!=*owner {continue}
            let mut gate=gate.replace("TIME","t");
            let slot=if m.layer_only == Some(true) {
                if *id!=piece.id {continue}
                if m.warmth!=0 {
                    fx.push_str(&format!(",lutyuv=u='val-({})':v='val+({})':enable='{gate}'",m.warmth,m.warmth));
                }
                if m.grain>0 {fx.push_str(&format!(",noise=c0s={}:c0f=u:enable='{gate}'",m.grain));}
                0
            } else {
                // Preserve legacy group moves except where a row has its own edit.
                let rank=session.layouts_v1.parallax[&stack].len()-1-index;
                if rank>=3 {continue}
                for (other,target,_,_,_,_,active,_,_,_) in &cameras {
                    if other.layer_only == Some(true) && *target==Some((stack,piece.id)) {
                        gate=format!("({gate})*(1-({}))",active.replace("TIME","t"));
                    }
                }
                2-rank
            };
            let [travel,push,blur]=m.depth[slot];
            let phase=phase.replace("TIME","t");
            // A front-facing plane at Z has a compensating rest size so
            // its projected extent matches the canvas before camera motion.
            let cover=m.overscan as f64/100.;
            let (scale,travel)=if m.perspective {
                let distance=1000.+f64::from(m.distance[slot]);
                let advance=1000.*(1.-100./f64::from(m.zoom));
                let divisor=format!("({distance}-{advance:.9}*{phase})");
                (format!("({cover}*{distance}/{divisor})"),format!("({}*1000/{divisor})",m.travel))
            }else{
                (format!("({cover}*(1+{:.9}*{phase}))",push as f64/100.-1.),travel.to_string())
            };
            let extra=format!("({gate}*({scale}-1))");
            let old=if scale_expr.is_empty(){"1"}else{&scale_expr};
            scale_expr=format!("({old})*(1+{extra})");
            for (j,expr) in [&mut x_expr,&mut y_expr].into_iter().enumerate() {
                let path=axes[j].replace("TIME","t");
                let extent=if j==0{1920}else{1080};
                *expr=format!("0.5+(({expr})-0.5)*(1+{extra})+{gate}*clip((0.5-{path})*{travel}/{extent},-{extra}/2,{extra}/2)");
            }
            if blur>0 {
                let sigma=(blur as f64*h as f64/1080.).max(0.1);
                fx.push_str(&format!(",gblur=sigma={sigma:.5}:enable='{gate}'"));
            }
        }
        if !scale_expr.is_empty(){
            fx.push_str(&format!(",scale=w='max(2,2*round(iw*({scale_expr})/2))':h='max(2,2*round(ih*({scale_expr})/2))':eval=frame,setsar=1"));
        }
        let start=frame(piece.start);
        let end=frame(piece.start+piece.len);
        let count=end-start;
        let transition=graphic_blends.get(&(piece.start,piece.id));
        let interval=format!("gte(n,{start})*lt(n,{end})");
        let mut enable=interval.clone();
        let scale=format!("scale={aw}:{ah}:force_original_aspect_ratio=decrease,setsar=1,format=yuva420p");
        if asset.duration_ms>0 {
            let read=piece.source_len.unwrap_or(piece.len);
            let preroll=piece.offset.min(4800);
            cmd.args(["-threads","1","-protocol_whitelist","file","-ss"])
                .arg(format!("{:.9}",(piece.offset-preroll) as f64/48000.)).arg("-t")
                .arg(format!("{:.9}",(read+preroll) as f64/48000.)).arg("-i").arg(original);
            if let Some(row)=session.scene_placements.get(&piece.id).and_then(|v|v.4) {
                enable=String::from("0");
                for &(track,a,b) in &windows {
                    if track==row && frame(a)<end && frame(b)>start {
                        enable.push_str(&format!("+gte(n,{})*lt(n,{})",frame(a).max(start),frame(b).min(end)));
                    }
                }
            }
            let (visible,lead,skip,phase)=picture_clock(piece);
            graph.push(format!("[{inputs}:v:0]{scale},settb=1/720000,setpts=(PTS-{preroll}*15)*{visible}/{read}-{phase},fps={num}/{den}:start_time=0:round=up:eof_action=pass,tpad=start_mode=clone:start={lead}:stop_mode=clone:stop=-1,trim=start_frame={skip}:end_frame={},setpts=N+{start}{fx}[item{i}]",skip+count));
        } else {
            let raw = original.with_extension("rgba");
            if !raw.exists() {
                let info = creator_probe::MediaInfo {
                    width: asset.width, height: asset.height, duration_ms: 0,
                    format: asset.format.clone(), streams: Vec::new(),
                };
                let mut file = File::open(original).map_err(|_| "Cannot open graphic.")?;
                let pixels = creator_probe::decode_still(&mut file, &info, &ctx.cancelled)?;
                let mut staged = tempfile::NamedTempFile::new_in(scratch.path()).map_err(|_| "Cannot stage graphic.")?;
                staged.write_all(&pixels).map_err(|_| "Insufficient space for graphic.")?;
                staged.persist_noclobber(&raw).map_err(|_| "Cannot cache graphic.")?;
            }
            cmd.args(["-threads", "1", "-f", "rawvideo", "-pixel_format", "rgba", "-video_size"])
                .arg(format!("{}x{}", asset.width, asset.height)).arg("-i").arg(raw);
            if fx.len()>static_end {
                fx.insert_str(static_end,&format!(",loop=loop={count}:size=1:start=0,settb={den}/{num},setpts=N+{start}"));
            }
            graph.push(format!("[{inputs}:v:0]{scale}{fx}[item{i}]"));
        }
        inputs+=1;
        let next=if i+1<graphics.len(){format!("base{}",i+1)}
            else if fades.is_empty(){"video".into()}else{"scene".into()};
        let base_index=if let Some((t,_))=transition {
            // Give each side a finite transparent surface in canvas coordinates.
            // Only the selected frames pass through the blend. No prefix buffering.
            let local=enable.replace("(n,", &format!("(n+{start},"));
            let filter=format!("color=black@0:s={w}x{h}:r={num}/{den},format=yuva420p,trim=end_frame={count},settb={den}/{num},setpts=N+{start}[canvas{i}];[canvas{i}][item{i}]overlay=x='W*({x_expr})-w/2':y='H*({y_expr})-h/2':enable='{local}',format=yuva420p");
            blend_side(&mut graph,t,piece.start,count,&filter,inputs,&mut outgoing,&format!("[pair{i}]"),true)?;
            if outgoing.is_some() {continue}
            graph.push(format!("[pair{i}]setpts=N+{start}[placed_pair{i}]"));
            i-1
        } else {i};
        // Blend the already alpha-composited picture against its original.
        // Outside the overlay both inputs are identical. Normal incurs no split.
        let blend=session.poses.get(&piece.id).map_or(0,|v|v.blend);
        let base=if blend==0 {format!("base{base_index}")}else{
            graph.push(format!("[base{base_index}]split[under{i}][plain{i}]"));
            format!("plain{i}")
        };
        let finish=if blend==0 {String::new()}else{
            let mode=if blend==1{"lighten"}else{"darken"};
            format!(",format=gbrp[mixed{i}];[under{i}]format=gbrp[ref{i}];[ref{i}][mixed{i}]blend=all_mode={mode},format=yuv420p")
        };
        let overlay=if transition.is_some() {
            format!("[placed_pair{i}]overlay=eof_action=pass:repeatlast=0:enable='{interval}'")
        } else {
            let eof=if asset.duration_ms>0 {"eof_action=pass:repeatlast=0:"} else {""};
            format!("[item{i}]overlay=x='W*({x_expr})-w/2':y='H*({y_expr})-h/2':{eof}enable='{enable}'")
        };
        graph.push(format!("[{base}]{overlay}{finish}[{next}]"));
    }
    if outgoing.is_some() {return Err("Missing graphics transition input.".into());}
    // CC-89. Fade the actual scene. An opaque opening graphic could
    // otherwise cover every frame of the animation. Both monitor and
    // delivery use the same absolute timeline clock, also on a mid-fade seek.
    if !fades.is_empty() {
        graph.push(format!("[scene]settb=1/48000,setpts=N*48000*{den}/{num}+{begin}{fades},settb={den}/{num},setpts=N[video]"));
    }
    if !stems && !mix.is_empty() {
        let mut voice=Vec::new();
        let mut music=Vec::new();
        for (slot,track) in tracks.iter().enumerate() {
            match buses.get(track).map(|v|v.0) {
                Some("Narration")=>voice.push(slot),
                Some("Music")=>music.push(slot),
                _=>{}
            }
        }
        if !voice.is_empty() && !music.is_empty() {
            // Split after the editable lane processing. The control signal
            // never reaches the master as an additional audible channel.
            let mut keys=String::new();
            for &i in &voice {
                graph.push(format!("{}asplit=2[voice{i}][key{i}]",mix[i]));
                mix[i]=format!("[voice{i}]");
                keys.push_str(&format!("[key{i}]"));
            }
            let sum=if voice.len()>1 {format!("amix=inputs={}:normalize=0:dropout_transition=0,",voice.len())}else{String::new()};
            let taps=music.iter().map(|i|format!("[tap{i}]")).collect::<String>();
            graph.push(format!("{keys}{sum}asplit={}{taps}",music.len()));
            for i in music {
                graph.push(format!("{}[tap{i}]sidechaincompress=threshold=0.05:ratio=4:attack=10:release=200:link=maximum:detection=rms,apad,atrim=end_sample={duration},asetpts=N/SR/TB[bed{i}]",mix[i]));
                mix[i]=format!("[bed{i}]");
            }
        }
    }
    if !mix.is_empty() && !session.export_stems {
        let sum = if mix.len() > 1 {
            format!("amix=inputs={}:normalize=0:dropout_transition=0,", mix.len())
        } else {
            String::new()
        };
        let resample = if let Some(rate) = playback.map(|p| p.3)
            .or_else(|| delivery.and_then(|d| d.0.audio_rate.map(NonZeroU32::get))) {
            let sample = |t: i64| (t as u128 * rate as u128).div_ceil(48000);
            let len = sample(end) - sample(begin);
            // Pad the storage tail only. The occurrence retains its exact sample count.
            let len = if playback.is_some() && output.is_some() {
                len.next_multiple_of(48)
            } else {
                len
            };
            format!(",aresample={rate},apad,atrim=end_sample={len},asetpts=N/SR/TB")
        } else {
            String::new()
        };
        // Preserve float headroom in the editable submix. Only the final
        // monitor and delivery buses should clip the sum of all lanes.
        let master = if stems || playback.is_some() && output.is_some() {
            "anull"
        } else {
            "asoftclip=type=hard"
        };
        graph.push(format!("{}{sum}{master}{resample}[audio]", mix.concat()));
    }
    // Draw only authored marks, below captions. Reuse each static alpha
    // mask for every frame. The main input controls output duration.
    let mut picture_label="[video]".to_owned();
    let mut zooms=Vec::new();
    let mut pivots=[Vec::new(),Vec::new()];
    let mut active_moves=Vec::new();
    // The compositor has normalized frame cadence. Perspective counts from one.
    let clock=format!("((on-1)*{den}/{num})");
    for (i,(m,_,a,b,lo,hi,gate,phase,axes,ramp)) in cameras.iter().enumerate(){
        check()?;
        let depth=m.mode==CameraMode::Parallax;
        if depth {
            if m.layer_only == Some(true) {continue}
            let active=gate.replace("TIME","t");
            if m.warmth!=0 {
                graph.push(format!("{picture_label}lutyuv=u='val-({})':v='val+({})':enable='{active}'[tone{i}]",m.warmth,m.warmth));
                picture_label=format!("[tone{i}]");
            }
            if m.grain>0 {
                graph.push(format!("{picture_label}noise=c0s={}:c0f=u:enable='{active}'[grain{i}]",m.grain));
                picture_label=format!("[grain{i}]");
            }
            continue
        }
        let z=m.zoom as f64/100.;
        if z>1. {
            active_moves.push(gate.replace("TIME","t"));
            let active=gate.replace("TIME",&clock);
            let amount=if m.curve==CameraCurve::Linear {format!("({:.9}*{phase})",z-1.)}
                else{format!("(pow({z:.9},{phase})-1)")}.replace("TIME",&clock);
            zooms.push(format!("if({active},{amount},0)"));
            for (path,axis) in axes.iter().zip(&mut pivots) {
                // Resolve the pivot in source space, without accumulating deltas.
                let path=path.replace("TIME",&clock);
                if m.scan_speed.is_some() {
                    // CC-93 already supplies a normalized pivot. The perspective
                    // transform below maps it to the available crop travel once.
                    axis.push(format!("if({active},{path},0)"));
                } else {
                    axis.push(format!("if({active},clip(({path}*{z:.9}-0.5)/{:.9},0,1),0)",z-1.));
                }
            }
        }
        if m.mode!=CameraMode::Focus || m.shape==CameraShape::None {continue}
        let [x,y]=m.points[0];
        let (cx,cy)=(x as f64*w as f64/10000.,y as f64*h as f64/10000.);
        let short=w.min(h) as f64;
        let rx=m.size[0] as f64*if m.shape==CameraShape::Rectangle{w as f64}else{short}/20000.;
        let ry=if m.shape==CameraShape::Rectangle{m.size[1] as f64*h as f64/20000.}else{rx};
        let distance=if m.shape==CameraShape::Circle {format!("hypot(X-{cx},Y-{cy})-{rx}")}
            else{format!("max(abs(X-{cx})-{rx},abs(Y-{cy})-{ry})")};
        let width=(short/540.).max(1.);
        let fade=if m.fade{
            let delay=(-a).max(0.);
            format!(",setpts=PTS+{delay}/TB,fade=in:st={}:d={ramp}:alpha=1,fade=out:st={}:d={ramp}:alpha=1,setpts=PTS-{delay}/TB",a+delay,b+delay-ramp)
        }else{String::new()};
        let active=format!("gte(t,{lo:.10})*lt(t,{hi:.10})");
        for layer in 0..3 {
            if layer==0 && (!m.vignette || m.blur==0 || m.opacity==100) ||
                layer==1 && (!m.vignette || m.opacity==0){continue}
            let tag=format!("mark{i}_{layer}");
            let alpha=match layer {
                0=>format!("255*gt({distance},0)"),
                1=>format!("255*{}/100*gt({distance},0)",m.opacity),
                _=>if m.glow{format!("255*max(lte(abs({distance}),{width}),0.7*exp(-abs({distance})/({width}*3)))")}
                    else{format!("255*lte(abs({distance}),{width})")}
            };
            let mask=format!("color=black:s={w}x{h}:r={num}/{den},trim=end_frame=1,format=gray,geq=lum='{alpha}',loop=-1:1:0,settb={den}/{num},setpts=N[{tag}mask]");
            graph.push(mask);
            let input=if layer==0 {
                let sigma=(m.blur as f64*h as f64/1080.).max(0.1);
                graph.push(format!("{picture_label}split[{tag}base][{tag}copy];[{tag}copy]gblur=sigma={sigma:.5}:enable='{active}'[{tag}ink]"));
                format!("[{tag}base]")
            }else{
                let [r,g,b]=if layer==1{m.tint}else{m.ink};
                graph.push(format!("color=0x{r:02x}{g:02x}{b:02x}:s={w}x{h}:r={num}/{den}[{tag}ink]"));
                picture_label.clone()
            };
            graph.push(format!("[{tag}ink][{tag}mask]alphamerge{fade}[{tag}rgba];{input}[{tag}rgba]overlay=shortest=1:enable='{active}'[{tag}]"));
            picture_label=format!("[{tag}]");
        }
    }
    if !zooms.is_empty(){
        let z=zooms.join("+");
        let [x,y]=pivots.map(|v|v.join("+"));
        // zoompan rounds the crop to chroma boundaries. Map a floating
        // source rectangle instead, without upscaling the whole movie.
        let edge=|size:&str,pivot:&str,far:u8|
            format!("(st(2,1/(1+{z}));{size}*((1-ld(2))*({pivot})+{far}*ld(2)))");
        let (left,right)=(edge("W",&x,0),edge("W",&x,1));
        let (top,bottom)=(edge("H",&y,0),edge("H",&y,1));
        let active=active_moves.join("+");
        let sampling=if delivery.is_some() {"cubic"}else{"linear"};
        graph.push(format!("{picture_label}perspective=sense=source:eval=frame:interpolation={sampling}:x0='{left}':y0='{top}':x1='{right}':y1='{top}':x2='{left}':y2='{bottom}':x3='{right}':y3='{bottom}':enable='{active}',setsar=1[camera]"));
        picture_label="[camera]".into();
    }
    // CC-112. Keep the complete composited picture inside the output canvas.
    // One caption raster per wrapped line, never one per movie frame. Absolute
    // cue times make seeks and export use the same portion of a long phrase.
    let picture=if lanes&1!=0 && !session.wait_scan && !session.band.is_empty(){
        use iced_tiny_skia::graphics::text::cosmic_text::{
            Align,Attrs,Buffer,Color,Family,FontSystem,Metrics,Shaping,SwashCache,Wrap
        };
        static FONTS:std::sync::LazyLock<std::sync::Mutex<(FontSystem,SwashCache)>>=
            std::sync::LazyLock::new(||std::sync::Mutex::new((FontSystem::new(),SwashCache::new())));
        let band=(h.div_ceil(36)*2).max(4);
        if h<=band+2{return Err("Choose a taller video for captions.".into());}
        let top=h-band;
        let blank=format!("black-{w}-{band}.png");
        let dir=scratch.path();
        if !dir.join(&blank).exists(){
            image::GrayImage::new(w,band).save(dir.join(&blank)).map_err(|_|"Cannot prepare caption bar.")?;
        }
        let mut manifest=String::from("ffconcat version 1.0\n");
        let mut cursor=begin;
        // PNG streams otherwise impose their own 25 fps clock. Compute
        // each boundary once from the same frame grid as the picture.
        // Subtract absolute microseconds so concat rounding cannot accumulate.
        let mut previous_us=0u128;
        let mut append=|name:&str,until:i64|{
            let stop=frame(until-begin)*u128::from(den)*1_000_000/u128::from(num);
            if stop>previous_us {
                let us=stop-previous_us;
                manifest.push_str(&format!("file {name}\noption framerate {num}/{den}\nduration {us}us\n"));
                previous_us=stop;
            }
        };
        let start=session.band.partition_point(|line|line.1<=begin);
        for (a,b,value) in &session.band[start..] {
            check()?;
            if *a>=end {break;}
            if *b<=cursor || value.trim().is_empty(){continue;}
            if value.len()>2048 {return Err("Shorten the caption before rendering.".into());}
            let text=value.split_whitespace().collect::<Vec<_>>().join(" ");
            let stem=format!("caption-{w}-{band}-{:x}",Sha256::digest(text.as_bytes()));
            let marker=dir.join(format!("{stem}.count"));
            let count=if let Some(n)=std::fs::read_to_string(&marker).ok().and_then(|s|s.parse::<usize>().ok()){
                n
            }else{
                let mut state=FONTS.lock().map_err(|_|"Cannot access caption fonts.")?;
                let (fonts,cache)=&mut *state;
                let mut buffer=Buffer::new(fonts,Metrics::new(band as f32*0.5,band as f32));
                buffer.set_size(fonts,Some(w as f32*0.94),None);
                buffer.set_wrap(fonts,Wrap::WordOrGlyph);
                buffer.set_text(fonts,&text,Attrs::new().family(Family::SansSerif),Shaping::Advanced);
                for line in &mut buffer.lines {line.set_align(Some(Align::Center));}
                buffer.shape_until_scroll(fonts,false);
                let count=buffer.layout_runs().count();
                if count==0 || count>64 || u64::from(w)*u64::from(band)*count as u64>32*1024*1024 {
                    return Err("Shorten the caption before rendering.".into());
                }
                if buffer.layout_runs().any(|r|r.glyphs.iter().any(|g|g.glyph_id==0)){
                    return Err("The selected caption language needs a compatible font.".into());
                }
                let mut raster=image::GrayImage::new(w,band*count as u32);
                buffer.draw(fonts,cache,Color::rgb(255,255,255),|x,y,dx,dy,color|{
                    for yy in 0..dy {for xx in 0..dx {
                        if let Some(p)=raster.get_pixel_mut_checked((x+xx as i32+(w as f32*0.03) as i32) as u32,(y+yy as i32) as u32) {
                            p.0[0]=p.0[0].max(color.a());
                        }
                    }}
                });
                drop(state);
                for i in 0..count {
                    check()?;
                    image::imageops::crop_imm(&raster,0,i as u32*band,w,band).to_image()
                        .save(dir.join(format!("{stem}-{i}.png"))).map_err(|_|"Cannot stage caption text.")?;
                }
                std::fs::write(marker,count.to_string()).map_err(|_|"Cannot index captions.")?;
                count
            };
            append(&blank,(*a).max(cursor));
            cursor=cursor.max(*a);
            for i in 0..count {
                let until=(*a+(*b-*a)*(i+1) as i64/count as i64).min(end);
                append(&format!("{stem}-{i}.png"),until.max(cursor));
                cursor=cursor.max(until);
            }
        }
        append(&blank,end);
        manifest.push_str(&format!("file {blank}\noption framerate {num}/{den}\n"));
        let file=dir.join("captions.ffconcat");
        std::fs::write(&file,manifest).map_err(|_|"Cannot stage caption timing.")?;
        // Per-file demux options require safe=0. This private manifest
        // contains only generated hash/size names, never cue text or paths.
        cmd.args(["-threads","1","-protocol_whitelist","file","-f","concat","-safe","0","-i"]).arg(file);
        graph.push(format!("{picture_label}scale={w}:{top}:force_original_aspect_ratio=decrease:force_divisible_by=2,pad={w}:{h}:(ow-iw)/2:({top}-ih)/2:black,setsar=1[above]"));
        graph.push(format!("[{inputs}:v]format=yuv420p[band]"));
        graph.push(format!("[above][band]overlay=x=0:y={top}:eof_action=repeat[captioned]"));
        inputs+=1;
        "[captioned]"
    }else{picture_label.as_str()};
    // CC-214/221. Carry the delivery color fields on the frames entering
    // the encoder, including those uploaded to a hardware surface.
    let color = "setparams=range=tv:color_primaries=bt709:color_trc=bt709:colorspace=bt709";
    let mapped = if native.is_some() {
        graph.push(format!("{picture}{color},format=yuv420p,hwupload_cuda,scale_cuda={dw}:{dh}:interp_algo=lanczos[device_video]"));
        "[device_video]"
    } else if delivery.is_some_and(|d| d.3.is_some()) {
        graph.push(format!("{picture}{color},format=nv12,hwupload[device_video]"));
        "[device_video]"
    } else if delivery.is_some() {
        graph.push(format!("{picture}{color}[delivery_video]"));
        "[delivery_video]"
    } else {
        picture
    };
    // CC-87. Decode the authorized timeline through the normal clock.
    // Send only interval metadata to the worker, never raw frames to the UI.
    if session.wait_scan {
        graph.push(if lanes == 1 {
            "[video]freezedetect=n=0.000000001:d=1,metadata=mode=print:file=-[events]"
        } else {
            "[audio]silencedetect=n=-60dB:d=1,ametadata=mode=print:file=-[events]"
        }.to_owned());
    }
    let script = scratch.path().join(if lanes == 2 {
        "audio.ffgraph"
    } else {
        "timeline.ffgraph"
    });
    std::fs::write(&script, graph.join(";\n")).map_err(|_| "Cannot stage timeline graph.")?;
    if delivery.is_some() && !session.chapters.is_empty(){
        let mut data=String::from(";FFMETADATA1\n");
        for (i,c) in session.chapters.iter().enumerate(){
            let start=c.at.ok_or("Resolve missing chapter anchors in Text before export.")?;
            let stop=session.chapters.get(i+1).and_then(|c|c.at).unwrap_or(duration);
            if start<0 || start>=stop || stop>duration || c.title.chars().any(char::is_control){
                return Err("Check duplicate or out-of-range chapter times in Text.".into());
            }
            let title=c.title.replace('\\',"\\\\").replace(';',"\\;").replace('#',"\\#").replace('=',"\\=");
            data.push_str(&format!("[CHAPTER]\nTIMEBASE=1/48000\nSTART={start}\nEND={stop}\ntitle={title}\n"));
        }
        let file=scratch.path().join("chapters.ffmeta");
        std::fs::write(&file,data).map_err(|_|"Cannot stage chapter metadata.")?;
        cmd.args(["-f","ffmetadata","-i"]).arg(file).arg("-map_chapters").arg(inputs.to_string());
    } else if delivery.is_some() {
        // Never inherit unrelated source chapters when no chapters were authored.
        cmd.args(["-map_chapters", "-1"]);
    }
    cmd.arg("-filter_complex_script").arg(script);
    if let Some((visual, _, _, _, _, _)) = playback {
        use std::process::Stdio;
        let input = match &observed {
            Some(file) => Stdio::from(file.try_clone().map_err(|_| "Cannot monitor timeline input.")?),
            None => Stdio::null(),
        };
        cmd.stdin(input)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_remove("FFREPORT")
            .env("OMP_WAIT_POLICY", "PASSIVE")
            .env("OMP_NUM_THREADS", "1")
            .env("OPENBLAS_NUM_THREADS", "1");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000);
        }
        if session.wait_scan {
            cmd.args(["-map", "[events]", "-threads", "1", "-f", "null", "-"]);
        } else if session.export_stems {
            let dir=output.ok_or("Choose a stem destination.")?;
            cmd.arg("-n");
            for (track,label) in tracks.iter().zip(&mix) {
                cmd.args(["-map",label,"-map_metadata","-1","-map_chapters","-1","-threads","1","-ac","2","-ar","48000","-c:a","pcm_f32le",
                    "-rf64","auto","-f","wav"]).arg(dir.join(format!("track-{}.wav",track+1)));
            }
        } else if let Some(path) = output {
            cmd.args([
                "-map",
                "[audio]",
                "-threads",
                "1",
                "-ac",
                "2",
                "-c:a",
                "pcm_f32le",
                "-rf64",
                "auto",
                "-f",
                "wav",
                "-n",
            ])
            .arg(path);
        } else if session.speech_pcm && !visual {
            cmd.args(["-map","[audio]","-threads","1","-ac","1","-ar","16000","-f","s16le","pipe:1"]);
        } else if visual {
            cmd.args([
                "-map",
                picture,
                "-threads",
                "1",
                "-fps_mode",
                "passthrough",
                "-pix_fmt",
                "rgba",
                "-f",
                "rawvideo",
                "pipe:1",
            ]);
        } else {
            cmd.args([
                "-map",
                "[audio]",
                "-threads",
                "1",
                "-ac",
                if stems {"16"} else {"2"},
                "-c:a",
                "pcm_f32le",
                "-f",
                "f32le",
                "pipe:1",
            ]);
        }
        return Ok((cmd, observed));
    }
    // The graph has already sampled the entire timeline. Do not run a
    // second output-rate conversion that can drop or duplicate frames.
    cmd.args(["-map", mapped, "-fps_mode:v", "passthrough", "-enc_time_base:v"])
        .arg(format!("{den}/{num}"))
        .arg("-threads:v")
        .arg(threads.max(1).to_string());
    if audio {
        cmd.args(["-map", "[audio]"]);
    }
    if let Some((profile, opts, encoder, ..)) = delivery {
        cmd.arg("-c:v").arg(encoder);
        let quality = opts.rate_control == "Quality";
        let q = opts.quality.to_string();
        if encoder.ends_with("_nvenc") {
            let upscale = native.is_some()
                || pieces.iter().filter(|p| p.lanes & 1 != 0).any(|p| {
                    session.items.iter().any(|a| {
                        a.source_id == Some(p.source)
                            && a.width > 0
                            && a.height > 0
                            && a.width < w
                            && a.height < h
                    })
                });
            let preset = match opts.compression.as_str() {
                "veryfast" => "p1",
                "slow" if !upscale => "p5",
                _ if upscale => "p1",
                _ => "p4",
            };
            cmd.args(["-preset", preset, "-tune", "hq", "-rc", "vbr"]);
            if quality {
                let cq = opts.quality.saturating_sub(if upscale { 2 } else { 0 }).max(1);
                cmd.arg("-cq").arg(cq.to_string()).args(["-b:v", "0"]);
            }
            if upscale {
                cmd.args(["-multipass", "disabled"]);
            }
        } else if encoder.ends_with("_amf") {
            cmd.args([
                "-quality",
                if opts.compression == "veryfast" {
                    "speed"
                } else {
                    "quality"
                },
            ]);
            if quality {
                cmd.args(["-rc", "cqp", "-qp_i", &q, "-qp_p", &q]);
            }
        } else if encoder.ends_with("_vaapi") {
            if quality {
                cmd.args(["-rc_mode", "CQP", "-qp", &q]);
            }
        } else if encoder.ends_with("_videotoolbox") {
            cmd.args(["-allow_sw", "0"]);
            if quality {
                cmd.arg("-q:v")
                    .arg((100 - opts.quality.saturating_sub(1)).to_string());
            }
        } else if encoder == "libvpx-vp9" {
            cmd.args([
                "-row-mt",
                "1",
                "-cpu-used",
                match opts.compression.as_str() {
                    "veryfast" => "5",
                    "slow" => "0",
                    _ => "2",
                },
            ]);
            if opts.rate_control == "Quality" {
                cmd.args(["-b:v", "0"]);
            }
        } else {
            cmd.arg("-preset").arg(&opts.compression);
        }
        if quality && encoder == opts.video_encoder(profile)? {
            cmd.arg("-crf").arg(&q);
        } else if !quality {
            cmd.arg("-b:v")
                .arg(opts.video_bitrate(profile, duration as f64 / 48000.)?.to_string());
        }
        if let Some(codec) = &profile.audio_codec {
            cmd.arg("-c:a")
                .arg(audio_encoder(codec)?)
                .arg("-ac")
                .arg(opts.channels.to_string())
                .arg("-ar")
                .arg(profile.audio_rate.ok_or("Missing audio rate.")?.to_string());
            if matches!(codec.as_str(), "aac" | "opus" | "vorbis") {
                cmd.arg("-b:a").arg(opts.audio_bitrate.to_string());
            }
            if codec == "opus" {
                cmd.arg("-compression_level").arg(opts.audio_quality.to_string());
            }
        }
        if profile.container != "webm" {
            cmd.args(["-movie_timescale", "48000"]);
        }
    }
    cmd.args([
        "-map_metadata",
        "-1",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-colorspace",
        "bt709",
        "-n",
    ])
    .arg(output.ok_or("Missing timeline destination.")?);
    Ok((cmd, None))
}
