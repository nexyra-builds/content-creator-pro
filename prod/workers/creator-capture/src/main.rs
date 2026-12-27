//! CC-63/64/75/78. One native capture session per worker. The parent owns
//! the command pipe. Losing it cancels selection or stops an active take.
#![cfg_attr(not(any(windows, target_os = "macos")), forbid(unsafe_code))]
#![cfg_attr(windows, deny(unsafe_code))]
#![deny(unsafe_op_in_unsafe_fn)]
mod sources;
mod take;
use creator_contracts::{TaskContext, domain::*};
use creator_ipc::capture::{Check, Control, MIC_SAMPLES, MIC_SECONDS, Report, Request, Update};
use std::{
    io::{self, BufRead, Read, Write},
    process::{Child, Command, ExitCode, Stdio},
    sync::{Arc, Mutex, atomic::Ordering, mpsc},
    time::Instant,
};

type Result<T> = std::result::Result<T, String>;

fn main() -> ExitCode {
    let mode = std::env::args().nth(1);
    if mode.as_deref() == Some("--notices") {
        print!(
            "{}",
            concat!(
                include_str!("../../../crates/creator-studio/assets/NOTICE.txt"),
                include_str!("../../../crates/creator-studio/assets/LICENSE-2.0.txt"),
                "\nnnnoiseless and RNNoise\n",
                include_str!("../../../crates/creator-audio/NNNOISELESS-LICENSE.txt")
            )
        );
        #[cfg(feature = "opencv-pip")]
        print!("{}", include_str!("../OPENCV-NOTICES.txt"));
        return ExitCode::SUCCESS;
    }
    if mode.as_deref() == Some("--self-check") {
        println!("{}", creator_ipc::capture::HEALTH);
        return ExitCode::SUCCESS;
    }
    let ffmpeg = std::env::current_exe()
        .unwrap_or_default()
        .with_file_name(format!("ffmpeg{}", std::env::consts::EXE_SUFFIX));
    #[cfg(target_os = "linux")]
    let ffmpeg = if !ffmpeg.is_file() {
        "/usr/bin/ffmpeg".into()
    } else {
        ffmpeg
    };
    if mode.as_deref() == Some("--sources-v1") {
        let flags = std::env::args().nth(2).unwrap_or_default();
        return match sources::enumerate(&ffmpeg, &flags) {
            Ok(sources) => {
                println!("{}", serde_json::to_string(&sources).unwrap());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::FAILURE
            }
        };
    }
    if mode.as_deref() != Some("--record-v1") {
        return ExitCode::from(2);
    }
    let mut line = String::new();
    if io::stdin().lock().take(65536).read_line(&mut line).is_err() {
        return ExitCode::FAILURE;
    }
    let Ok(req) = serde_json::from_str::<Request>(&line) else {
        return ExitCode::from(2);
    };
    let mut replay = Vec::new();
    if req.check == Some(Check::Replay) {
        replay.resize(MIC_SAMPLES, 0f32);
        if io::stdin()
            .lock()
            .read_exact(bytemuck::cast_slice_mut(&mut replay))
            .is_err()
        {
            return ExitCode::FAILURE;
        }
    }
    let (tx, rx) = mpsc::sync_channel(4);
    std::thread::spawn(move || {
        for line in io::stdin()
            .lock()
            .lines()
            .map_while(std::result::Result::ok)
        {
            let Ok(control) = serde_json::from_str::<Control>(&line) else {
                break;
            };
            if tx.send(control).is_err() {
                break;
            }
        }
    });
    let out = io::stdout();
    let mut out = out.lock();
    let mut send = |update, peaks, preview: Option<&VideoFrame>| -> Result<()> {
        // Bound the GUI handoff independently of native capture resolution.
        let mut rgba = Vec::new();
        let size = preview.map(|src| {
            let [w, h] = src.size;
            let step = w.div_ceil(640).max(h.div_ceil(360)).max(1);
            for y in (0..h).step_by(step as usize) {
                let row = y as usize * src.stride;
                for x in (0..w).step_by(step as usize) {
                    let i = row + x as usize * 4;
                    let p = &src.pixels[i..i + 4];
                    if src.format == "bgra8" {
                        rgba.extend_from_slice(&[p[2], p[1], p[0], 255]);
                    } else {
                        rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
                    }
                }
            }
            [w.div_ceil(step), h.div_ceil(step)]
        });
        let header = Report {
            generation: req.generation,
            update,
            size,
            peaks,
        };
        writeln!(
            out,
            "{}",
            serde_json::to_string(&header).map_err(|e| e.to_string())?
        )
        .and_then(|_| out.write_all(&rgba))
        .and_then(|_| match &header.update {
            Update::MicSample { samples } => out.write_all(bytemuck::cast_slice(samples)),
            _ => Ok(()),
        })
        .and_then(|_| out.flush())
        .map_err(|e| e.to_string())
    };
    let result = take::record(&req, &ffmpeg, rx, replay, &mut send);
    let (update, code) = match result {
        Ok(true) => (Update::Saved, ExitCode::SUCCESS),
        Ok(false) => (Update::Cancelled, ExitCode::SUCCESS),
        Err(e) => (Update::Error(e), ExitCode::FAILURE),
    };
    let _ = send(update, [0.; 2], None);
    code
}

// CC-63.05. Never detach a child that might still own a device or encoder.
struct Process(Child);
impl Drop for Process {
    fn drop(&mut self) {
        // Release encoder stdin so a short take can flush its current fragment
        // on source failure. Capture children have null stdin and stop at once.
        if self.0.stdin.take().is_some() {
            for _ in 0..75 {
                if matches!(self.0.try_wait(), Ok(Some(_))) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        }
        if !matches!(self.0.try_wait(), Ok(Some(_))) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
}
