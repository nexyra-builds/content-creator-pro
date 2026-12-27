//! CC-213 / CC-214 / CC-216 / CC-221. Frozen, cancellable desktop delivery.
//! Every source read needs the active session's explicit content grant.

use crate::{Editor, Message, Session};
use creator_contracts::{TaskContext, domain::*};
use creator_delivery::cc_214::EncodingOptions;
use iced::Task;
use std::{path::PathBuf, sync::{Arc, atomic::Ordering}, time::Duration};

pub const PRESETS: [&str;6] = ["Maximum Quality (4K)", "High Quality (1080p)", "Web Optimized", "Social Media Optimized", "Small File Size", "Custom Configuration"];
#[derive(Debug, Clone)]
pub enum Msg {
    Open,
    MatchRecording(bool),
    Preset(&'static str),
    Select(&'static str, &'static str),
    Text(&'static str, String),
    Start,
    Cancel,
    Progress(u64,u64,u64,Duration,&'static str),
    Finished(u64,Option<(u128,u64)>,Result<Option<PathBuf>,String>),
    OpenOutput(bool),
    Opened(Result<(),String>),
}
pub struct State {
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
    pub still_duration: String,
    pub duration: Option<f64>,
    pub scope: String,
    pub status: String,
    pub error: String,
    pub progress: f32,
    pub remaining: Option<Duration>,
    pub output: Option<PathBuf>,
    // CC-214. One bounded verified result owned by this editor session.
    recent: Arc<std::sync::Mutex<Option<([u8;32],Arc<[u8]>)>>>,
    route: &'static str,
    epoch: u64,
    owner: Option<Arc<TaskContext>>,
}
impl Default for State {
    fn default()->Self { Self {
        busy:false,match_recording:true,preset:PRESETS[1],container:"MP4",codec:"H.264",width:"1920".into(),height:"1080".into(),fps:"60".into(),aspect:"16:9",
        rate_control:"Quality",bitrate:"16000".into(),quality:"16".into(),compression:"Balanced",audio:"AAC",audio_rate:"48000",audio_bitrate:"256".into(),channels:"Stereo",audio_quality:"10".into(),target_size:"100".into(),still_duration:"5".into(),duration:None,scope:"Project sequence; selected source when no sequence is authored".into(),status:String::new(),error:String::new(),progress:0.,remaining:None,output:None,recent:Default::default(),route:"",epoch:0,owner:None,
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
        if let Some(duration)=self.duration{options.video_bitrate(&profile,duration)?;}
        Ok((profile,options))
    }
    pub fn size_estimate(&self)->String {
        let Ok((profile,options))=self.configuration()else{return "Correct the settings to calculate an estimate.".into()};
        let Some(seconds)=self.duration else{return "Size estimate needs a known project duration.".into()};
        if options.rate_control=="Quality"{return "File size varies with content at the selected quality.".into();}
        let Ok(video)=options.video_bitrate(&profile,seconds)else{return "The target size is too small for these settings.".into()};
        let audio=options.audio_bitrate(&profile);
        format!("Estimated {:.1} MiB · actual size may vary",(video+audio)as f64*seconds/8./1024./1024.*1.03)
    }
}

impl Editor {
    pub fn export_action(&mut self,message:Msg)->Task<Message>{
        // Reject stale inspector events before allocating an export job or
        // presenting a native chooser. Record only produces a project asset.
        if matches!(message, Msg::Start) {
            if self.panel != crate::Panel::Export || self.recorder.commands.is_some()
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
        match message {
            Msg::Open => {
                if self.export.busy { return Task::none(); }
                self.export.error.clear();
                // CC-51 / CC-213. A panel visit reads only committed session
                // metadata. Start still validates the frozen project on disk.
                if let Some(seconds) = self.session.sequence_seconds {
                    self.export.duration = Some(seconds);
                    self.export.scope = "Current authored project sequence".into();
                } else if let Some(source) = self.session.selected.and_then(|i| self.session.items.get(i)) {
                    self.export.duration = Some(if source.duration_ms == 0 {
                        self.export.still_duration.parse().unwrap_or(5.)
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
                    self.export.channels="Stereo";self.export.audio_quality="10".into();self.export.compression="Balanced";self.export.rate_control="Quality";
                }
                self.export.preset=name;
                match name{
                    "Maximum Quality (4K)"=>{self.export.width="3840".into();self.export.height="2160".into();self.export.quality="16".into();self.export.bitrate="45000".into();self.export.compression="Smallest";self.export.rate_control="Quality";self.export.aspect="16:9";},
                    "High Quality (1080p)"=>{self.export.width="1920".into();self.export.height="1080".into();self.export.quality="16".into();self.export.bitrate="16000".into();self.export.compression="Balanced";self.export.rate_control="Quality";self.export.aspect="16:9";},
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
                    "resolution"=>match value{"4K UHD"=>{self.export.width="3840".into();self.export.height="2160".into();},"1440p"=>{self.export.width="2560".into();self.export.height="1440".into();},"1080p"=>{self.export.width="1920".into();self.export.height="1080".into();},"720p"=>{self.export.width="1280".into();self.export.height="720".into();},_=>()},
                    "aspect"=>{self.export.aspect=value;if let Some((n,d))=value.split_once(':').and_then(|(n,d)|Some((n.parse::<u32>().ok()?,d.parse::<u32>().ok()?))){if let Ok(width)=self.export.width.parse::<u32>(){self.export.height=((u64::from(width)*u64::from(d)/u64::from(n)/2)*2).max(16).to_string();}}},_=>()}
            }
            Msg::Text(field,value) if !self.export.busy=>{
                if value.len()>32{return Task::none();}self.export.preset=PRESETS[5];self.export.error.clear();
                match field{"width"=>{self.export.width=value;self.export.aspect="Custom";},"height"=>{self.export.height=value;self.export.aspect="Custom";},"fps"=>self.export.fps=value,"bitrate"=>self.export.bitrate=value,"quality"=>self.export.quality=value,"audio_bitrate"=>self.export.audio_bitrate=value,"audio_quality"=>self.export.audio_quality=value,"target"=>self.export.target_size=value,"still"=>{self.export.still_duration=value;if self.session.sequence_seconds.is_none()&&self.session.selected.and_then(|i|self.session.items.get(i)).is_some_and(|asset|asset.duration_ms==0){self.export.duration=self.export.still_duration.parse().ok();}},_=>()}
            }
            Msg::Start if !self.export.busy=>{
                if self.busy||self.project_processing(){self.export.error="Finish the active project operation before exporting.".into();return Task::none();}
                let (profile,options)=match self.export.configuration(){Ok(config)=>config,Err(error)=>{self.export.error=error;return Task::none();}};
                let still=match self.export.still_duration.parse::<f64>(){Ok(value) if value.is_finite()&&(0.1..=86_400.).contains(&value)=>value,_=>{self.export.error="Choose a still-image duration between 0.1 seconds and 24 hours.".into();return Task::none();}};
                let session=self.session.clone();let original_owner=session.project;
                self.export.epoch=self.export.epoch.wrapping_add(1);let epoch=self.export.epoch;
                let project=session.project.map_or(u128::from(epoch)+1,|owner|owner.0);
                let revision=session.project.map_or(0,|owner|owner.1);
                let owner=Arc::new(TaskContext{project:Some(project),revision:Some(revision),job:Some(u128::from(epoch)+1),..Default::default()});
                self.export.owner=Some(owner.clone());self.export.busy=true;self.export.error.clear();self.export.output=None;self.export.progress=0.;self.export.remaining=None;self.export.status="Preparing export…".into();
                let budget=self.perf.config.as_ref().map(|config|config.hw.budget(&config.settings));
                let name=session.document.as_ref().or(session.file.as_ref()).and_then(|p|p.file_stem()).and_then(|s|s.to_str()).unwrap_or("Untitled project");
                let filename=format!("{name}.{}",profile.container);
                // CC-51 / CC-213. The native save chooser belongs to the
                // editor, including when its window occupies the full screen.
                let mode=self.perf.config.as_ref().map(|c|c.settings.mode).unwrap_or_default();
                let high_quality=self.export.preset==PRESETS[1];
                self.export.route="";
                let match_recording=high_quality && self.export.match_recording
                    && session.sequence_seconds.is_none() && session.selected.and_then(|i|session.items.get(i))
                        .is_some_and(|a|a.name()=="Recording.mp4" && (a.width,a.height)==(1920,1080));
                let recent=self.export.recent.clone();
                let mut request=Some((session,profile,options,owner,budget,filename,recent));
                return iced::window::get_latest().then(|id|match id{
                    Some(id)=>iced::window::run_with_handles(id,|handles|rfd::AsyncFileDialog::new().set_parent(&handles)).map(Ok),
                    None=>Task::done(Err("The application window is unavailable. Retry export.".to_owned())),
                }).then(move|dialog|{
                    let Some((session,profile,options,owner,budget,filename,recent))=request.take() else{return Task::none();};
                    let dialog=match dialog{Ok(dialog)=>dialog,Err(error)=>return Task::done(Message::Export(Msg::Finished(epoch,original_owner,Err(error))))};
                    Task::stream(iced::stream::channel(8,move|mut output|async move{
                    use iced::futures::SinkExt;
                    let selected=dialog.set_title("Export video").set_file_name(filename)
                        .add_filter("Video",&[profile.container.as_str()]).save_file().await;
                    let result=if let Some(selected)=selected{
                        let progress=std::sync::Mutex::new(output.clone());
                        tokio::task::spawn_blocking(move||{
                            let available=budget.unwrap_or_else(||creator_resources::Hardware::detect().budget(&creator_resources::Settings::default()));
                            let budget=ResourceBudget{ram_bytes:available.memory_bytes,gpu_bytes:0,scratch_bytes:0,threads:available.threads};
                            run_export(&owner,session,profile,options,budget,selected.path().to_owned(),still,mode,high_quality,match_recording,recent,&|done,total,elapsed,route|{
                                if let Ok(mut sender)=progress.try_lock(){let _=sender.try_send(Message::Export(Msg::Progress(epoch,done,total,elapsed,route)));}
                            }).map(Some)
                        }).await.unwrap_or_else(|_|Err("The export worker stopped. The previous destination was kept.".into()))
                    }else{Ok(None)};
                    let _=output.send(Message::Export(Msg::Finished(epoch,original_owner,result))).await;
                    }))
                });
            }
            Msg::Cancel=>{if let Some(owner)=&self.export.owner{owner.cancelled.store(true,Ordering::Release);self.export.status="Cancelling export…".into();}}
            Msg::Progress(epoch,done,total,elapsed,route) if epoch==self.export.epoch&&self.export.busy=>{
                self.export.progress=done as f32/total.max(1)as f32;
                self.export.route=route;
                self.export.status=if done>=total{format!("{route} · Verifying video and audio…")}else{format!("{route} · Frame {done} of {total}")};
                self.export.remaining=(done>=8&&done<total).then(||Duration::try_from_secs_f64(elapsed.as_secs_f64()/done as f64*(total-done)as f64).ok()).flatten();
            }
            Msg::Finished(epoch,owner,result) if epoch==self.export.epoch=>{
                self.export.busy=false;self.export.owner=None;self.export.remaining=None;
                match result{Ok(Some(path))=>{self.export.progress=1.;self.export.status=if owner==self.session.project{format!("Export complete · {} · Verified",self.export.route)}else{"Export complete for the previously selected project revision. The output passed independent decoding checks.".into()};self.export.output=Some(path);},Ok(None)=>self.export.status="Export cancelled.".into(),Err(error)=>{self.export.status="Export not completed.".into();self.export.error=error;}}
            }
            Msg::OpenOutput(folder)=>{
                if let Some(path)=self.export.output.clone(){return Task::perform(async move{tokio::task::spawn_blocking(move||{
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
        Task::none()
    }
}

/// CC-213 / CC-214 / CC-216 / CC-221. Hold the complete session workspace
/// through encoding, validate authorized bytes, and publish only a verified output.
fn run_export(ctx:&TaskContext,session:Session,mut profile:DeliveryProfile,mut options:EncodingOptions,budget:ResourceBudget,mut destination:PathBuf,still_seconds:f64,mode:creator_resources::Mode,high_quality:bool,match_recording:bool,recent:Arc<std::sync::Mutex<Option<([u8;32],Arc<[u8]>)>>>,progress:&(dyn Fn(u64,u64,Duration,&'static str)+Sync))->Result<PathBuf,String>{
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
    if snapshot.clips.is_empty(){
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
    let fallback=snapshot.clips.is_empty();
    let simple=fallback && snapshot.settings.layouts.is_empty() && snapshot.dependencies.is_empty()
        && snapshot.dependency_versions.is_empty() && snapshot.settings.intent==ProjectIntent { trade_show:snapshot.settings.intent.trade_show.clone(), ..Default::default() };
    let selected_id=selected.map(|asset|asset.source_id.or(asset.identity.map(|id|id.0))).flatten();
    let mut required=std::collections::BTreeSet::new();
    if fallback{required.insert(selected_id.ok_or("The selected source identity is unavailable.")?);}else{
        required.extend(snapshot.clips.iter().map(|clip|clip.source.0));required.extend(snapshot.audio.iter().map(|track|track.source.0));
        required.extend(snapshot.graphics.iter().filter_map(|graphic|graphic.source.map(|source|source.0)));
        for layout in &snapshot.settings.layouts{required.extend(layout.layers.iter().filter_map(|graphic|graphic.source.map(|source|source.0)));}
    }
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
        loop{check()?;let n=file.read(&mut buffer).map_err(|_|"Cannot verify an export original.")?;if n==0{break;}digest.update(&buffer[..n]);bytes+=n as u64;}
        let after=file.metadata().map_err(|_|"Cannot inspect an export original.")?;
        if bytes!=media.original.bytes||<[u8;32]>::from(digest.finalize())!=media.original.sha256||after.modified().ok()!=before.modified().ok(){return Err("An original changed since it was imported. Reauthorize it before exporting.".into());}
        let info=creator_probe::inspect(&media.original.path)?;
        if info.streams.iter().any(|stream|stream.rotation!=0){return Err("This source has rotation metadata that the shared export compositor cannot yet apply safely.".into());}
        media.streams=info.streams.iter().map(|stream|StreamDescriptor{index:stream.index,device:None,codec:stream.codec.clone(),time_base:if creator_probe::is_still(&info.format){Rate{numerator:NonZeroU32::new(1000).unwrap(),denominator:NonZeroU32::new(1).unwrap()}}else{Rate{numerator:NonZeroU32::new(stream.time_base_den).unwrap(),denominator:NonZeroU32::new(stream.time_base_num).unwrap()}},geometry:(stream.width>0).then(||Rect{origin:Point{x:0.,y:0.},width:stream.width as f32,height:stream.height as f32})}).collect();
        media.metadata=Some(MediaMetadata{format:info.format.clone(),duration_ms:info.duration_ms,width:info.width,height:info.height});
        file.rewind().map_err(|_|"Cannot rewind an original.")?;grants.insert(media.id.0,Arc::new(Mutex::new(file)));infos.insert(media.id.0,info);
    }
    if fallback{
        let id=selected_id.unwrap();let info=infos.get(&id).ok_or("The selected source cannot be inspected.")?;
        let video=info.streams.iter().find(|stream|stream.kind=="video").ok_or("Select a video or still image for video export.")?;
        // CC-213/214. Resolve this option only from the verified original.
        // Explicit rates and authored sequences always keep the chosen grid.
        if match_recording && video.frame_rate_den>0 && [30u32,60].iter().any(|f|f.checked_mul(video.frame_rate_den)==Some(video.frame_rate_num)){
            profile.video.as_mut().unwrap().fps=Rate{numerator:NonZeroU32::new(video.frame_rate_num/video.frame_rate_den).unwrap(),denominator:NonZeroU32::MIN};
        }
        let millis=if info.duration_ms==0{(still_seconds*1000.).round()as u64}else{info.duration_ms};
        // CC-26 / CC-30 / CC-214. An occurrence's original span must use
        // the actual stream clock. A millisecond UI duration is not that clock.
        // A static image has no native presentation interval. Its export-only
        // hold clock uses milliseconds so fractional durations remain exact.
        let rate=if creator_probe::is_still(&info.format){Rate{numerator:NonZeroU32::new(1000).unwrap(),denominator:NonZeroU32::new(1).unwrap()}}else{Rate{numerator:NonZeroU32::new(video.time_base_den).ok_or("Invalid source clock.")?,denominator:NonZeroU32::new(video.time_base_num).ok_or("Invalid source clock.")?}};
        // The rounded container duration can extend past the last picture,
        // especially when exporting 30 fps captures at 60 fps.
        let ticks=video.duration_ts.filter(|_|!creator_probe::is_still(&info.format)).map(u128::from)
            .unwrap_or_else(||(u128::from(millis)*u128::from(rate.numerator.get())).div_ceil(1000*u128::from(rate.denominator.get())));
        let span=TimeSpan{start:Timestamp{ticks:0,rate},end_exclusive:Timestamp{ticks:i64::try_from(ticks).map_err(|_|"The source is too long.")?,rate}};
        snapshot.clips=vec![Occurrence{id:ClipId(1),source:SourceId(id),stream:video.index,original:span,sequence:span}];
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
    let (scene,pins)=creator_media_scene(ctx,&snapshot,&layout)?;
    let estimates=creator_delivery::cc_213::estimate_delivery_variants(ctx,&snapshot,std::slice::from_ref(&profile),&[]).map_err(|_|"Cannot estimate this project interval and output profile.")?;
    let seconds=estimates.first().and_then(|estimate|estimate.duration).ok_or("The project has no exportable duration.")?.as_secs_f64();
    if !seconds.is_finite()||seconds<=0.{return Err("The project duration is invalid.".into());}
    let previous=match destination.symlink_metadata(){Ok(meta)=>{
        if !meta.is_file(){return Err("The destination is not a regular file.".into());}
        let mut file=File::open(&destination).map_err(|_|"Cannot read the existing output.")?;let mut hash=Sha256::new();let mut bytes=0;let mut buffer=[0u8;65_536];loop{check()?;let n=file.read(&mut buffer).map_err(|_|"Cannot verify the existing output.")?;if n==0{break;}hash.update(&buffer[..n]);bytes+=n as u64;}Some((hash.finalize().into(),bytes))
    },Err(error)if error.kind()==std::io::ErrorKind::NotFound=>None,Err(_)=>return Err("Cannot inspect the output destination.".into())};
    let temp=tempfile::Builder::new().prefix(".ccpro-export-").tempdir_in(&parent).map_err(|_|"Cannot reserve export staging space.")?;
    // Freeze the canonical authored document using the existing serializer,
    // including graphics, gains, source digests and timing. No partial UI hash
    // can stand in for a complete project revision.
    let frozen=temp.path().join("frozen.projectdb");
    creator_storage::cc_032::save_transactional_snapshot(ctx,ProjectCommand::Create(&snapshot),&frozen).map_err(|_|"Cannot freeze the authored project for export.")?;
    let db=rusqlite::Connection::open_with_flags(&frozen,rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(|_|"Cannot read the frozen export identity.")?;
    let canonical:Vec<u8>=db.query_row("SELECT digest FROM revisions LIMIT 1",[],|row|row.get(0)).map_err(|_|"Cannot read the frozen project digest.")?;
    let mut identity=Sha256::new();identity.update(&canonical);identity.update(serde_json::to_vec(&profile).map_err(|_|"Cannot freeze the output profile.")?);identity.update(format!("{options:?}").as_bytes());options.project_digest=identity.finalize().into();
    drop(db);
    let staged=temp.path().join(format!("output.{}",profile.container));
    // Pin the complete project, input digests, interpretation and Performance
    // policy. Cached bytes never skip original checks or final verification.
    let key:[u8;32]=Sha256::new().chain_update(options.project_digest)
        .chain_update(format!("{mode:?}/{high_quality}")).finalize().into();
    let limit=(budget.ram_bytes/32).min(256<<20);
    let hit=recent.lock().ok().and_then(|mut slot|{
        if slot.as_ref().is_some_and(|(k,b)|*k!=key||b.len() as u64>limit){*slot=None;}
        slot.as_ref().map(|(_,b)|b.clone())
    });
    let mut encoded=None;
    if let Some(data)=hit {
        use std::io::Write;
        let mut file=File::create_new(&staged).map_err(|_|"Cannot stage a cached export.")?;
        let mut hash=Sha256::new();
        for chunk in data.chunks(256*1024){
            check()?;hash.update(chunk);file.write_all(chunk).map_err(|_|"Cannot write the cached export.")?;
        }
        encoded=Some(FileRecord{path:staged.clone(),bytes:data.len() as u64,sha256:hash.finalize().into()});
        progress(1,1,Duration::ZERO,"Verified cache");
    } else if simple && let Some(id)=selected_id && let Some(file)=grants.get(&id)
        && infos.get(&id).is_some_and(|i|i.streams.first().is_some_and(|s|s.codec=="h264" && !s.alpha)) {
        encoded=creator_delivery::cc_214::encode_accelerated_mp4(ctx,&scene.content,&profile,&staged,&pins,file,&options,budget,mode,high_quality,progress)?;
    }
    let encoded=match encoded {
        Some(record)=>record,
        None=>{
            check()?;
            creator_delivery::cc_214::encode_cpu_mp4(ctx,&scene.content,&profile,&staged,&pins,&grants,&options,budget,
                &|done,total,time|progress(done,total,time,"CPU · compositor"))?
        }
    };
    // A still cache or completed decoder may outlive an edited original.
    // Recheck every original before committing the destination.
    for media in snapshot.media.iter().filter(|media|required.contains(&media.id.0)) {
        check()?;let mut file=grants.get(&media.id.0).ok_or("An export grant disappeared.")?.lock().map_err(|_|"An export grant is unavailable.")?;
        file.rewind().map_err(|_|"Cannot recheck an export original.")?;
        let mut digest=Sha256::new();let mut bytes=0u64;let mut buffer=[0u8;65_536];
        loop{check()?;let n=file.read(&mut buffer).map_err(|_|"Cannot recheck an export original.")?;if n==0{break;}digest.update(&buffer[..n]);bytes+=n as u64;}
        if bytes!=media.original.bytes||<[u8;32]>::from(digest.finalize())!=media.original.sha256{return Err("An original changed during export. The previous destination was kept.".into());}
    }
    let duration=Duration::try_from_secs_f64(seconds).map_err(|_|"The project duration exceeds the delivery clock.")?;
    let result=creator_delivery::cc_221::publish_verified_output(ctx,&encoded,&profile,&destination,duration,options.channels,previous,budget.threads)?;
    if result.file.bytes<=limit && let Ok(file)=File::open(&result.file.path) {
        let mut data=Vec::new();
        if file.take(limit+1).read_to_end(&mut data).ok()==Some(result.file.bytes as usize)
            && <[u8;32]>::from(Sha256::digest(&data))==result.file.sha256 && let Ok(mut slot)=recent.lock(){
            *slot=Some((key,data.into()));
        }
    }
    Ok(result.file.path)
}

// CC-39 / CC-214. Keep the same immutable scene compiler used by preview.
fn creator_media_scene(ctx:&TaskContext,snapshot:&ProjectSnapshot,layout:&LayoutVariant)->Result<(ScenePlan,creator_delivery::cc_214::ScenePins),String>{
    creator_delivery::cc_214::compile_scene(ctx,snapshot,layout)
}
