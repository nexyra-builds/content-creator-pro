//! CC-08 / CC-84. Native metadata entry point. Only inspect local files explicitly
//! selected by the user. CC-38 frame rendering remains a separate work item.
#![forbid(unsafe_code)]

mod headers;

use creator_probe::{HEALTH, PROTOCOL};
use std::path::Path;
use std::process::ExitCode;

/// CC-08. Preserve non-UTF-8 file names and reject unknown operations or extra args.
fn main() -> ExitCode {
    let mut argv = std::env::args_os().skip(1);
    let action = argv.next();
    match (
        action.as_deref().and_then(|x| x.to_str()),
        argv.next(),
        argv.next(),
    ) {
        (Some("--self-check"), None, None) => match creator_probe::verify_runtime() {
            Ok(()) => println!("{HEALTH}"),
            Err(reason) => println!("{PROTOCOL} ERROR {}", reason.replace(['\n', '\r'], " ")),
        },
        (Some("--probe"), Some(path), None) => match headers::inspect(Path::new(&path)) {
            Ok(info) => match serde_json::to_string(&info) {
                Ok(info) if info.len() < 65_000 => println!("{PROTOCOL} {info}"),
                _ => return ExitCode::from(4),
            },
            Err(reason) => println!("{PROTOCOL} ERROR {}", reason.replace(['\n', '\r'], " ")),
        },
        _ => {
            eprintln!(
                "Content Creator Pro by Nexyra | creator-render --self-check | --probe <local file>"
            );
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
