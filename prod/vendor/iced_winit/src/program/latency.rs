//! CC-59.01/.07. Opt-in native stage timings, without message or media contents.
//! CCPRO_UI_TRACE names a new local JSONL file. A bounded, nonblocking channel
//! keeps file I/O off the event thread. Render return is not physical presentation.

use crate::core::{time::Instant, window};
use std::{cell::RefCell, collections::HashMap, fs::OpenOptions, io::Write,
    sync::{OnceLock, atomic::{AtomicU64, Ordering}, mpsc::{SyncSender, sync_channel}}};

struct Record {
    stage: &'static str,
    at_us: u128,
    elapsed_us: u128,
    window: Option<window::Id>,
}
struct Trace {
    epoch: Instant,
    sender: SyncSender<Record>,
    dropped: AtomicU64,
}
static TRACE: OnceLock<Option<Trace>> = OnceLock::new();
thread_local! {
    static INPUT: RefCell<HashMap<window::Id, Instant>> = RefCell::new(HashMap::new());
}

fn trace() -> Option<&'static Trace> {
    TRACE.get_or_init(|| {
        let path = std::env::var_os("CCPRO_UI_TRACE")?;
        let mut options = OpenOptions::new();
        let _ = options.write(true).create_new(true);
        #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; let _ = options.mode(0o600); }
        let mut file = match options.open(path) {
            Ok(file) => file,
            Err(_) => { eprintln!("CC-59: cannot create the requested UI timing file."); return None; }
        };
        let (sender, receiver) = sync_channel::<Record>(8192);
        let _writer = std::thread::Builder::new().name("ccpro-ui-timings".into()).spawn(move || {
            while let Ok(record) = receiver.recv() {
                let window = record.window.map_or_else(|| "null".into(), |id| id.to_string());
                if writeln!(file, "{{\"stage\":\"{}\",\"at_us\":{},\"elapsed_us\":{},\"window\":{}}}",
                    record.stage, record.at_us, record.elapsed_us, window).is_err() { break; }
            }
        }).ok()?;
        Some(Trace { epoch: Instant::now(), sender, dropped: AtomicU64::new(0) })
    }).as_ref()
}

/// One measured native stage; disabled runs do not read the clock.
pub(super) struct Span { start: Option<Instant>, stage: &'static str, window: Option<window::Id> }
impl Span {
    pub(super) fn new(stage: &'static str, window: Option<window::Id>) -> Self {
        Self { start: trace().map(|_| Instant::now()), stage, window }
    }
}
impl Drop for Span {
    fn drop(&mut self) {
        if let (Some(start), Some(trace)) = (self.start, trace()) {
            let record = Record { stage: self.stage, at_us: trace.epoch.elapsed().as_micros(),
                elapsed_us: start.elapsed().as_micros(), window: self.window };
            if trace.sender.try_send(record).is_err() { let _ = trace.dropped.fetch_add(1, Ordering::Relaxed); }
        }
    }
}

pub(super) fn input(window: window::Id) {
    if trace().is_some() { INPUT.with_borrow_mut(|pending| { let _ = pending.entry(window).or_insert_with(Instant::now); }); }
}

pub(super) fn render_return(window: window::Id) {
    if let Some(trace) = trace() {
        if let Some(start) = INPUT.with_borrow_mut(|pending| pending.remove(&window)) {
            drop(Span { start: Some(start), stage: "input_to_render_return", window: Some(window) });
        }
        let dropped = trace.dropped.swap(0, Ordering::Relaxed);
        if dropped > 0 && trace.sender.try_send(Record { stage: "dropped_records", at_us: trace.epoch.elapsed().as_micros(),
            elapsed_us: u128::from(dropped), window: Some(window) }).is_err() {
            let _ = trace.dropped.fetch_add(dropped, Ordering::Relaxed);
        }
    }
}
