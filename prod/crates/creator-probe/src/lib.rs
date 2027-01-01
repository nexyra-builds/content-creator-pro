//! CC-04 / CC-08 / CC-84. Bounded, isolated content inspection and authorized decoding.
#![forbid(unsafe_code)]

mod local;
pub use local::{decode_still, inspect_local, tool, verify_runtime};

use serde::{Deserialize, Serialize};
use std::{
    io::Read,
    path::Path,
    process::{Command, Stdio},
    time::{Duration, Instant},
};

pub const PROTOCOL: &str = "CCP-PROBE/2";
pub const HEALTH: &str =
    "CCP-PROBE/2 ready metadata=media-streams,images,safe-svg render=unavailable";
/// CC-84. No playlists, URL demuxers, concat scripts or image-sequence paths.
pub const DEMUXERS: &str = "mov,matroska,webm,avi,mpeg,mpegts,ogg,mp3,aac,wav,aiff,flac,gif,apng,png_pipe,jpeg_pipe,webp_pipe,tiff_pipe,bmp_pipe,avif,image2pipe,\
    dds_pipe,dpx_pipe,exr_pipe,hdr_pipe,j2k_pipe,jpegls_pipe,jpegxl_pipe,jpegxs_pipe,pam_pipe,pbm_pipe,pcx_pipe,pfm_pipe,pgm_pipe,pgmyuv_pipe,pgx_pipe,phm_pipe,ppm_pipe,psd_pipe,qoi_pipe,sgi_pipe,sunrast_pipe,xbm_pipe,xpm_pipe,xwd_pipe,ico,\
    asf,asf_o,flv,live_flv,kux,mxf,nut,rm,dv,gxf,wtv,ivf,yuv4mpegpipe,m4v,mpegvideo,mpegtsraw,mjpeg,h261,h263,h264,hevc,av1,obu,vvc,vc1,vc1test,dirac,dnxhd,avs2,avs3,apv,cavsvideo,evc,mjpeg_2000,\
    argo_brp,avs,bethsoftvid,bfi,c93,dfa,hxvs,ifv,ipu,ivr,jv,lmlm4,luodat,mgsts,mm,mods,moflex,mv,mvi,paf,pdv,pmp,rl2,sdr2,sga,siff,simbiosis_imx,smush,swf,tiertexseq,tmv,usm,vividas,wc3movie,\
    w64,caf,au,amr,amrnb,amrwb,ac3,eac3,ac4,dts,dtshd,truehd,mlp,ape,wv,tak,tta,shn,mpc,mpc8,dsf,oma,voc,qcp,gsm,loas,sox,spdif,xwma,mmf,nistsphere,ircam,avr,bonk,codec2,ilbc,qoa,aptx,aptx_hd,sbc,\
    4xm,3dostr,anm,bink,binka,bmv,cine,cdxl,dhav,dsicin,dxa,ea,film_cpk,filmstrip,flic,gdv,hnm,idcin,iff,ipmovie,iv8,lvf,lxf,mtv,mxg,nsv,nuv,psxstr,pva,r3d,roq,rpl,ser,smjpeg,smk,thp,ty,vivo,vmd,wsvqa,xmv,yop";

pub use creator_contracts::domain::StreamInfo;

/// CC-84. Actual content metadata. Zero duration denotes a static image;
/// animated WebP/GIF/APNG remain time-based sources rather than flattened stills.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct MediaInfo {
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub format: String,
    #[serde(default)]
    pub streams: Vec<StreamInfo>,
}

pub fn is_still(format: &str) -> bool {
    matches!(
        format,
        "PNG" | "JPEG" | "WEBP" | "SVG" | "TIFF" | "BMP" | "AVIF" | "GIF-STILL"
            | "HEIF" | "HEIF-OIIO" | "TGA" | "RAW" | "FITS" | "ICO" | "DDS" | "DPX" | "EXR" | "HDR" | "J2K" | "JPEGLS"
            | "JPEGXL" | "JPEGXS" | "PAM" | "PBM" | "PCX" | "PFM" | "PGM" | "PGMYUV"
            | "PGX" | "PHM" | "PPM" | "PSD" | "QOI" | "SGI" | "SUNRAST" | "XBM" | "XPM" | "XWD"
    )
}

pub fn self_check() -> Result<(), String> {
    let reply = invoke(None)?;
    if reply == HEALTH {
        Ok(())
    } else if let Some(reason) = reply.strip_prefix(&format!("{PROTOCOL} ERROR ")) {
        Err(reason.to_owned())
    } else {
        Err("Incompatible media worker.".into())
    }
}

/// CC-84. Validate the complete response before publishing any source capability.
pub fn inspect(path: &Path) -> Result<MediaInfo, String> {
    let reply = invoke(Some(path))?;
    let body = reply
        .strip_prefix(PROTOCOL)
        .and_then(|body| body.strip_prefix(' '))
        .ok_or("Invalid metadata received from the media worker.")?;
    if let Some(error) = body.strip_prefix("ERROR ") {
        return Err(error.to_owned());
    }
    let info: MediaInfo = serde_json::from_str(body)
        .map_err(|_| "Invalid metadata received from the media worker.")?;
    if info.streams.len() > 64
        || info.format.len() > 32
        || info.streams.is_empty()
        || (info.width == 0) != (info.height == 0)
        || info.width > 16_384
        || info.height > 16_384
        || (is_still(&info.format)
            && (info.duration_ms != 0
                || info.width == 0
                || u64::from(info.width) * u64::from(info.height) * 4 > 128 * 1024 * 1024))
        || (!is_still(&info.format) && info.duration_ms == 0)
        || info.streams.iter().any(|stream| {
            stream.codec.is_empty()
                || stream.codec.len() > 64
                || !matches!(stream.kind.as_str(), "video" | "audio")
                || stream.time_base_num == 0
                || stream.time_base_den == 0
                || (stream.width == 0) != (stream.height == 0)
        })
    {
        return Err("Invalid metadata received from the media worker.".into());
    }
    Ok(info)
}

/// CC-04 / CC-08. Drain the bounded reply while waiting: rich stream metadata
/// must not fill a small Windows pipe and deadlock the worker's final write.
fn invoke(path: Option<&Path>) -> Result<String, String> {
    let missing = "Media worker missing. Build creator-render beside the desktop app.";
    let worker = tool("creator-render")?;
    let mut command = Command::new(worker);
    command.stdin(Stdio::null());
    if let Some(source) = path {
        // CC-84. The editor owns the picker permission. Pass a seekable
        // descriptor to the signed helper instead of reopening a pathname.
        #[cfg(target_os = "macos")]
        {
            use std::os::unix::fs::OpenOptionsExt;
            let denied = "Select an accessible regular media file.";
            let input = std::fs::File::options()
                .read(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(source)
                .map_err(|_| denied)?;
            if !input.metadata().is_ok_and(|m| m.is_file()) {
                return Err(denied.into());
            }
            command.arg("--probe").arg("/dev/fd/0").stdin(Stdio::from(input));
        }
        #[cfg(not(target_os = "macos"))]
        command.arg("--probe").arg(source);
    } else {
        command.arg("--self-check");
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| missing)?;
    let pipe = child
        .stdout
        .take()
        .ok_or("Cannot read media worker response.")?;
    let supervisor = std::thread::current();
    let reader = match std::thread::Builder::new()
        .name("media-probe-reply".into())
        .spawn(move || {
            let mut bytes = Vec::new();
            let result = pipe.take(65_537).read_to_end(&mut bytes).map(|_| bytes);
            // CC-04 / CC-84. Completion wakes this request's supervisor;
            // normal worker exit need not wait for the next polling interval.
            supervisor.unpark();
            result
        }) {
        Ok(reader) => reader,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Cannot read media worker response.".into());
        }
    };
    let start = Instant::now();
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => break Ok(()),
            Ok(Some(status)) => {
                break Err(if status.code() == Some(3) {
                    "Select an accessible regular media file."
                } else {
                    "The media worker could not complete this request."
                });
            }
            Ok(None) if start.elapsed() < Duration::from_secs(30) => {
                std::thread::park_timeout(Duration::from_millis(if reader.is_finished() {
                    1
                } else {
                    12
                }))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break Err("Media inspection timed out; the current project was kept.");
            }
        }
    };
    let bytes = reader
        .join()
        .map_err(|_| "Cannot read media worker response.")?
        .map_err(|_| "Cannot read media worker response.")?;
    result?;
    if bytes.len() > 65_536 {
        return Err("Media worker response exceeded its limit.".into());
    }
    let output = String::from_utf8(bytes).map_err(|_| "Invalid media worker response.")?;
    if output.lines().count() != 1 {
        return Err("Invalid media worker response.".into());
    }
    Ok(output.trim_end().to_owned())
}
