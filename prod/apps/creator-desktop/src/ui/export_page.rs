//! CC-213 / CC-214 / CC-216. Editable delivery controls and actual job progress.
use super::*;
use crate::export::{Msg, PRESETS};
use iced::widget::{column, progress_bar};

pub(super) fn view(e: &Editor) -> El<'static> {
    let s=&e.export;
    let action=M::Export;
    let input=|label: &'static str, key: &'static str, value: &str| -> El<'static> {
        column![text(label).size(13),text_input(label,value).on_input(move|v|M::Export(Msg::Text(key,v))).padding(9)].spacing(4).into()
    };
    let select=|label: &'static str, key: &'static str, choices: Vec<&'static str>, value: &'static str| -> El<'static> {
        column![text(label).size(13),pick_list(choices,Some(value),move|v|M::Export(Msg::Select(key,v))).width(Fill).padding(9)].spacing(4).into()
    };
    let title = if s.busy && s.writing { "Writing file to disk" } else { "Export video" };
    let mut page=column![text(title).size(23),hint(s.scope.clone())].spacing(12).width(Fill);
    if e.recorder.commands.is_some() {
        page=page.push(button(text("Back to recording controls")).on_press(M::Show(P::Record)))
            .push(hint("Export uses the saved timeline or selected source. A live take is available after you stop recording."));
    }
    if s.busy {
        let route = if s.route.is_empty() { "Preparing…" } else { s.route };
        let step = if s.writing { s.file_step } else { "" };
        let gpu = if route.contains("NVENC") || step.contains("NVDEC") {
            Some(0)
        } else if route.contains("AMD") {
            Some(1)
        } else if route.contains("VideoToolbox") || step.contains("VideoToolbox") {
            Some(2)
        } else {
            None
        };
        let (cores, ram, load) = if let Some((cores, bytes, load)) = s.usage {
            let ram = if bytes < 1_000_000_000 {
                format!("{} MB", bytes / 1_000_000)
            } else {
                format!("{:.1} GB", bytes as f64 / 1e9)
            };
            (format!("{cores:.1}"), ram, gpu.and_then(|i| load[i]))
        } else {
            ("—".into(), "—".into(), None)
        };
        let value = load.map_or_else(|| "—".to_owned(), |n| format!("{n}%"));
        let metric = |label: &'static str, value: String| {
            column![
                hint(label).size(11.5).wrapping(w::text::Wrapping::None),
                text(value).size(16).wrapping(w::text::Wrapping::None)
            ].spacing(3).width(Fill)
        };
        let divider = || container(Space::new(1, 30)).style(|t| {
            container::Style::default().background(tone(t, LINE))
        });
        let resources = container(row![
            metric("CPU cores", cores), divider(), metric("App RAM", ram), divider(), metric("GPU load", value)
        ].align_y(Center).spacing(9)).padding([10, 12]).width(Fill).style(quiet);
        let step = if step.is_empty() { String::new() } else { format!("\n{step}") };
        let details = format!(
            "Requested  ·  {}\nProcessing  ·  {route}{step}\n\nCPU shows average logical cores in use. RAM adds resident memory for the editor and its workers, including shared pages. GPU load is device-wide. Dedicated video encoding can be active even at 0%. A dash means no reading or no applicable device.",
            s.requested
        );
        page = page
            .push(row![
                text(s.status.clone()).size(14).width(Fill),
                text(format!("{:.0}%", (100. * s.progress).floor())).size(14)
                    .style(|t| w::text::Style { color: Some(tone(t, CYAN)) }),
            ].align_y(Center).spacing(6))
            .push(progress_bar(0.0..=1.0, s.progress).height(7).style(|t| progress_bar::Style {
                background: tone(t, LINE).into(),
                bar: blend(tone(t, iced::color!(0x3877ff)), tone(t, CYAN)),
                border: Border::default().rounded(4),
            }))
            .push(hint(format!("Processing · {route}")))
            .push(tooltip(resources, container(text(details).size(12)).max_width(275).padding(6),
                tooltip::Position::Left).style(quiet));
        if let Some(left) = s.remaining {
            let left = if left.as_secs() < 60 {
                format!("{}s", left.as_secs().max(1))
            } else {
                format!("{}m {:02}s", left.as_secs() / 60, left.as_secs() % 60)
            };
            page = page.push(hint(format!("About {left} left for video. Audio and file checks follow.")));
        }
        return page.push(pill("Cancel export", action(Msg::Cancel), 1)).into();
    }
    let book=&e.session.layouts_v1;
    if !book.saved.is_empty(){
        page=page.push(text("Saved layouts").size(15));
        for (i,item) in book.saved.iter().enumerate(){
            let name=item.delivery.as_ref().and_then(|d|d.fields.get("preset")).map(String::as_str).unwrap_or("Project layout");
            page=page.push(button(text(format!("{} · {} × {} · #{}",name,item.size[0],item.size[1],i+1)).size(13))
                .on_press_maybe((!e.busy).then_some(M::Layout(item.size,Some(i),false,None))).width(Fill));
        }
    }
    let recording=s.preset==PRESETS[1] && e.session.sequence_seconds.is_none()
        && e.session.selected.and_then(|i|e.session.items.get(i)).is_some_and(|a|a.name()=="Recording.mp4" && (a.width,a.height)==(1920,1080));
    page=page.push(column![text("Editable preset").size(13),pick_list(PRESETS.to_vec(),Some(s.preset),move|v|M::Export(Msg::Preset(v))).width(Fill).padding(9)].spacing(4))
        .push(select("Container","container",vec!["MP4","MOV","WebM"],s.container))
        .push(select("Video codec","codec",if s.container=="WebM"{vec!["VP9"]}else{vec!["H.264","HEVC"]},s.codec))
        .push(select("Resolution","resolution",vec!["4K UHD","1440p","1080p","720p","Custom"],match(s.width.as_str(),s.height.as_str()){("3840","2160")=>"4K UHD",("2560","1440")=>"1440p",("1920","1080")=>"1080p",("1280","720")=>"720p",_=>"Custom"}))
        .push(row![input("Width (pixels)","width",&s.width),input("Height (pixels)","height",&s.height)].spacing(10))
        .push(select("Aspect ratio","aspect",vec!["16:9","9:16","1:1","4:5","4:3","Custom"],s.aspect))
        .push_maybe(recording.then(||iced::widget::checkbox("Keep recording rate (30 or 60 fps)",s.match_recording).on_toggle(|v|M::Export(Msg::MatchRecording(v)))))
        .push_maybe((!recording||!s.match_recording).then(||input("Frames per second (number or numerator/denominator)","fps",&s.fps)))
        .push(hint("Frame timing uses the original presentation timestamps. Higher frame rates repeat frames; interpolation is not available. Upscaling does not add source detail."))
        .push(select("Rate control","rate",vec!["Quality","Advanced CRF","Bitrate","Target size"],s.rate_control));
    let source=e.session.splices.iter().flat_map(|v|v.iter()).filter(|p|p.lanes&1!=0)
        .find_map(|p|e.session.source_index.get(&p.source).and_then(|&i|e.session.items.get(i)))
        .or_else(||e.session.selected.and_then(|i|e.session.items.get(i)));
    if let Some(seconds)=s.duration {
        page=page.push(hint(format!("Duration · {:.3} seconds",seconds)));
        if s.preset=="Shorts / Reels · Vertical" && seconds>180. {
            page=page.push(hint("Longer than three minutes. Review the destination’s current duration limit."));
        }
    }
    let config=s.configuration();
    if let Ok((profile,_))=&config && let Some(v)=&profile.video {
        let frame=e.session.frame_recipe.as_ref();
        let [left,top,right,bottom]=frame.map_or([0;4],|f|f.crop);
        let fill=frame.is_some_and(|f|f.fill);
        let fit=if fill{"Fill · center crop"}else{"Fit · preserve aspect"};
        page=page.push(hint(format!("{fit} · crop L{left}% T{top}% R{right}% B{bottom}%")));
        if let Some(asset)=source.filter(|a|a.width>0 && a.height>0) {
            let (w,h)=(asset.width as f64*(100-left-right) as f64/100.,asset.height as f64*(100-top-bottom) as f64/100.);
            let (x,y)=(v.width as f64/w,v.height as f64/h);
            let scale=if fill{x.max(y)}else{x.min(y)};
            let out=v.fps.numerator.get() as f64/v.fps.denominator.get() as f64;
            let fps=asset.streams.iter().find(|s|s.kind=="video" && s.frame_rate_den>0 && s.frame_rate_num>0)
                .map(|s|s.frame_rate_num as f64/s.frame_rate_den as f64);
            let rate=if let Some(n)=fps{
                let out=if recording && s.match_recording && matches!(n,30.|60.){n}else{out};
                let change=if (n-out).abs()<0.00001{"same cadence"}else if n<out{"repeat frames"}else{"drop frames"};
                format!("{n:.3} → {out:.3} fps · {change}")
            }else{format!("{out:.3} fps output")};
            let scale=if scale>1.00001{format!(" · {:.2}× upscale",scale)}else{String::new()};
            page=page.push(hint(format!("First picture · {} × {} → {} × {}{scale}\n{rate}",asset.width,asset.height,v.width,v.height)));
        }
        if let Some(f)=frame && (f.fill || f.crop!=[0;4]) {
            page=page.push(hint("Review camera moves and text near cropped edges."));
        }
        page=page.push(hint("Save a copy to adjust its crop in Background without changing the original. Switching layouts discards unsaved export options."))
            .push(button(text("Save as new destination")).on_press_maybe((!e.busy).then_some(M::SaveDestination(true))));
        if book.delivery.is_some(){
            page=page.push(button(text("Update this destination")).on_press_maybe((!e.busy).then_some(M::SaveDestination(false))));
            if [v.width,v.height]==book.size {
                let mut f=frame.cloned().unwrap_or(creator_contracts::domain::FrameRecipe{opacity:100,..Default::default()});
                f.fill=!fill;
                page=page.push(button(if fill{"Fit in this layout"}else{"Fill this layout"}).on_press_maybe((!e.busy).then_some(M::FrameRecipe(Some(f)))));
            }
        }
    }
    page=page.push(hint("Creates a local file. Check the platform’s current upload guidance before sharing."));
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
        .push(hint(s.size_estimate(&config)))
        .push_maybe((!s.preparation.is_empty()).then(||hint(s.preparation.clone())))
        .push_maybe((!s.route.is_empty()).then(||hint(format!("Processing · {}",s.route))))
        .push_maybe((s.preview_file.is_some() && s.preparing.is_some()).then(||button(text("Play encoded preview")).on_press(action(Msg::PlayConversion))))
        .push(hint(if s.rate_control=="Advanced CRF" || s.codec=="VP9" {
            "CPU encoder · Uses the selected codec and compression settings."
        } else { match e.perf.config.as_ref().map(|c|c.settings.mode).unwrap_or_default(){
            creator_resources::Mode::Cpu=>"CPU only · Compatible recordings can reuse encoded video.",
            creator_resources::Mode::Auto=>"Automatic · Uses hardware video encoding first, with CPU fallback.",
            creator_resources::Mode::Accelerated=>"Prefer device · Uses hardware video encoding when supported. Audio and some effects use CPU.",
        }}));
    let error=config.err();
    if let Some(error)=&error{page=page.push(text(error.clone()));}
    if !s.error.is_empty(){page=page.push(text(s.error.clone()));}
    if !s.status.is_empty() {
        page = page.push(text(s.status.clone()));
    }
    let ready = e.session.sequence_seconds.is_some_and(|s| s.is_finite() && s > 0.)
        || e.session.selected.and_then(|i| e.session.items.get(i))
            .is_some_and(|asset| asset.inspected && asset.unavailable.is_none()
                && asset.identity.is_some_and(|(_, bytes)| bytes > 0));
    page=page.push(button(text("Export…")).on_press_maybe((ready && !e.busy && error.is_none()
        && !e.closing && e.recorder.check.is_none()).then_some(action(Msg::Start))).padding(12));
    if let Some(path)=&s.output{
        page=page.push(hint(path.to_string_lossy().into_owned())).push(row![button(text("Play output")).on_press(action(Msg::OpenOutput(false))),button(text("Open folder")).on_press(action(Msg::OpenOutput(true)))].spacing(8));
    }
    page.into()
}
