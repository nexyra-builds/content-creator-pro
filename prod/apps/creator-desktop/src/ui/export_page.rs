//! CC-213 / CC-214 / CC-216. Editable delivery controls and actual job progress.
use super::*;
use crate::export::{Msg, PRESETS};
use iced::widget::{column, pick_list, progress_bar};

pub(super) fn view(e: &Editor) -> El<'static> {
    let s=&e.export;
    let action=M::Export;
    let input=|label: &'static str, key: &'static str, value: &str| -> El<'static> {
        column![text(label).size(13),text_input(label,value).on_input(move|v|M::Export(Msg::Text(key,v))).padding(9)].spacing(4).into()
    };
    let select=|label: &'static str, key: &'static str, choices: Vec<&'static str>, value: &'static str| -> El<'static> {
        column![text(label).size(13),pick_list(choices,Some(value),move|v|M::Export(Msg::Select(key,v))).width(Fill).padding(9)].spacing(4).into()
    };
    let mut page=column![text("Export video").size(23),hint(s.scope.clone())].spacing(12).width(Fill);
    if s.busy {
        page=page.push(progress_bar(0.0..=1.0,s.progress)).push(text(s.status.clone()));
        if let Some(left)=s.remaining {page=page.push(hint(format!("Estimated video rendering remaining: {}m {}s · audio and verification follow",left.as_secs()/60,left.as_secs()%60)));}
        return page.push(button("Cancel export").on_press(action(Msg::Cancel))).into();
    }
    let recording=s.preset==PRESETS[1] && e.session.sequence_seconds.is_none()
        && e.session.selected.and_then(|i|e.session.items.get(i)).is_some_and(|a|a.name()=="Recording.mp4" && (a.width,a.height)==(1920,1080));
    page=page.push(column![text("Editable preset").size(13),pick_list(PRESETS.to_vec(),Some(s.preset),move|v|M::Export(Msg::Preset(v))).width(Fill).padding(9)].spacing(4))
        .push(select("Container","container",vec!["MP4","MOV","WebM"],s.container))
        .push(select("Video codec","codec",if s.container=="WebM"{vec!["VP9"]}else{vec!["H.264","HEVC"]},s.codec))
        .push(select("Resolution","resolution",vec!["4K UHD","1440p","1080p","720p","Custom"],match(s.width.as_str(),s.height.as_str()){("3840","2160")=>"4K UHD",("2560","1440")=>"1440p",("1920","1080")=>"1080p",("1280","720")=>"720p",_=>"Custom"}))
        .push(row![input("Width (pixels)","width",&s.width),input("Height (pixels)","height",&s.height)].spacing(10))
        .push(select("Aspect ratio","aspect",vec!["16:9","9:16","1:1","4:3","Custom"],s.aspect))
        .push_maybe(recording.then(||iced::widget::checkbox("Keep recording rate (30 or 60 fps)",s.match_recording).on_toggle(|v|M::Export(Msg::MatchRecording(v)))))
        .push_maybe((!recording||!s.match_recording).then(||input("Frames per second (number or numerator/denominator)","fps",&s.fps)))
        .push(hint("Frame timing uses the original presentation timestamps. Higher frame rates repeat frames; interpolation is not available. Upscaling does not add source detail."))
        .push(select("Rate control","rate",vec!["Quality","Advanced CRF","Bitrate","Target size"],s.rate_control));
    if s.rate_control=="Quality" {
        let level = (36 - s.quality.parse::<i32>().unwrap_or(16)).clamp(2,20) / 2;
        page=page.push(text(format!("Video quality   {level} / 10")))
            .push(iced::widget::slider(1..=10,level,|v| M::Export(Msg::Text("quality",(36 - 2*v).to_string()))))
            .push(row![hint("Smaller file"),iced::widget::horizontal_space(),hint("Best quality")]);
    }
    if s.rate_control=="Advanced CRF" {
        page=page.push(input("CRF (0–51) · 16 recommended","quality",&s.quality));
        if s.quality.parse::<u8>().is_ok_and(|crf|crf>=30) {
            page=page.push(text("Heavy compression. Text and faces may break up. 51 is the lowest quality."));
        }
    }
    if e.session.sequence_seconds.is_none()
        && let Some(a)=e.session.selected.and_then(|i|e.session.items.get(i))
        && a.width>0 && a.height>0
        && (s.width.parse::<u32>().is_ok_and(|w| w>a.width) || s.height.parse::<u32>().is_ok_and(|h| h>a.height)) {
        page=page.push(hint(format!("Upscaling {} × {} to {} × {}. Fine detail is limited by the source.",a.width,a.height,s.width,s.height)));
    }
    if s.rate_control=="Bitrate"{page=page.push(input("Video bitrate (kbps)","bitrate",&s.bitrate));}
    if s.rate_control=="Target size"{page=page.push(input("Target file size (MiB; estimate)","target",&s.target_size)).push(hint("Target size derives a feasible average bitrate. Container overhead and content variation prevent an exact size guarantee."));}
    page=page.push(select("Compression effort","compression",vec!["Fast","Balanced","Smallest"],s.compression))
        .push(text("Audio").size(19))
        .push(select("Audio codec","audio",match s.container{"WebM"=>vec!["Opus","Vorbis","None"],"MOV"=>vec!["AAC","PCM 16-bit","PCM 24-bit","ALAC","None"],_=>vec!["AAC","None"]},s.audio));
    if s.audio!="None"{
        page=page.push(select("Sample rate (Hz)","sample",if s.audio=="Opus"{vec!["48000"]}else{vec!["16000","22050","24000","32000","44100","48000","88200","96000"]},s.audio_rate))
            .push(select("Channels","channels",vec!["Mono","Stereo"],s.channels));
        if !matches!(s.audio,"PCM 16-bit"|"PCM 24-bit"|"ALAC"){page=page.push(input("Audio bitrate (kbps)","audio_bitrate",&s.audio_bitrate));}
        if s.audio=="Opus"{page=page.push(input("Audio encoding complexity (0–10)","audio_quality",&s.audio_quality));}
    }
    page=page.push(input("Still-image duration (seconds)","still",&s.still_duration))
        .push(hint(s.size_estimate()))
        .push(hint(match e.perf.config.as_ref().map(|c|c.settings.mode).unwrap_or_default(){
            creator_resources::Mode::Cpu=>"CPU only · Compatible recordings can reuse encoded video.",
            creator_resources::Mode::Auto=>"Automatic · Compares encoders for compatible H.264 sources. Layered edits use the CPU compositor.",
            creator_resources::Mode::Accelerated=>"Prefer device · Checks hardware encoders for compatible H.264 sources. Layered edits use the CPU compositor.",
        }));
    let error=s.configuration().err();
    if let Some(error)=&error{page=page.push(text(error.clone()));}
    if !s.error.is_empty(){page=page.push(text(s.error.clone()));}
    if !s.status.is_empty(){page=page.push(text(s.status.clone()));}
    let ready = e.session.sequence_seconds.is_some_and(|s| s.is_finite() && s > 0.)
        || e.session.selected.and_then(|i| e.session.items.get(i))
            .is_some_and(|asset| asset.inspected && asset.unavailable.is_none()
                && asset.identity.is_some_and(|(_, bytes)| bytes > 0));
    page=page.push(button("Export…").on_press_maybe((ready && error.is_none() && !e.busy
        && !e.project_processing()).then_some(action(Msg::Start))).padding(12));
    if let Some(path)=&s.output{
        page=page.push(hint(path.to_string_lossy().into_owned())).push(row![button("Play output").on_press(action(Msg::OpenOutput(false))),button("Open folder").on_press(action(Msg::OpenOutput(true)))].spacing(8));
    }
    page.into()
}
