//! CC-157 · Implement connection profiles and explicit context sharing
//! Assignment: planning/tickets/CC-157.md
//! Prerequisites: CC-154, CC-155

use creator_contracts::{Failure, TaskContext, domain::*};

use secrecy::{ExposeSecret, SecretString};
use std::{sync::atomic::Ordering, time::SystemTime};

pub const OPENAI_URL: &str = "https://api.openai.com/v1";
pub const OPENAI_ACCOUNT: &str = "animation-openai";

// A one-use, in-memory authorization. Only this module can construct it.
// No project history, credentials or media paths are part of the wire context.
pub struct Approval {
    pub(crate) shared: SharedContext,
    pub(crate) model: String,
    pub(crate) owner: (Option<u128>, Option<u64>, u128),
    pub(crate) scope: ToolScope,
    pub(crate) target: Option<(TimeSpan, VideoProfile)>,
    pub(crate) credential: SecretString,
    pub(crate) probe: bool,
    pub(crate) discover: bool,
    pub(crate) pull: Option<std::sync::Arc<std::sync::Mutex<String>>>,
    pub(crate) save_key: bool,
}

pub enum Request {
    Pull(std::sync::Arc<std::sync::Mutex<String>>),
    Discover(Option<SecretString>),
    Test(Option<SecretString>),
    Generate {
        target: Option<VideoProfile>,
        code: Option<String>,
    },
}

pub const SERVICE: &str = "com.nexyra.content-creator-pro";

// CC-157.01. Local profile metadata only. No key, endpoint, grants or project data.
pub const PROFILE_DB: &str = "ai-connections-v1.sqlite3";
pub const PROFILE_SCHEMA: &str = "CREATE TABLE IF NOT EXISTS ai_profiles_v1 (
    provider TEXT PRIMARY KEY, credential_ref TEXT NOT NULL, model TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS ai_estimates_v1 (
    provider TEXT PRIMARY KEY, budget TEXT NOT NULL, blended_rate TEXT NOT NULL
) STRICT";
pub const MISSING_KEY: &str = "No saved OpenAI key found. Add one in Settings → AI.";

/// CC-157 · Implement connection profiles and explicit context sharing
///
/// Endpoints, execution location and a model's actual tool capabilities can differ.
///
/// A presenter can see what will be sent, where it executes and which features are available before using the assistant.
///
/// # Implementation checklist
/// - [ ] `CC-157.01` Use OS credential stores and opaque references.
/// - [ ] `CC-157.02` Provide Test connection and model, URL, location and capability discovery.
/// - [ ] `CC-157.03` Negotiate context, usage, streaming, tools and vision.
/// - [ ] `CC-157.04` Keep project history local and redact keys from all outputs.
/// - [ ] `CC-157.05` Show selected source, transcript cues and frames before external transfer.
/// - [ ] `CC-157.06` Block unauthorized cloud paths including localhost proxies and respect approved self-hosted scope.
/// - [ ] `CC-157.07` Keep manual authoring functional.
///
/// # Required behavior and failure handling
/// Run canary credentials through connection failure, project export, worker launch and log collection. Verify no disclosure and zero unauthorized remote requests in local-only mode.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub fn authorize_provider_context(
    ctx: &TaskContext,
    profile: &ConnectionProfile,
    consent: ToolScope,
    draft: &AnimationDraft,
    request: Request,
) -> Result<Approval, Failure> {
    let denied = Failure::Invalid("Review the connection and approve this request again.");
    let local = profile.provider == "Ollama";
    let discover = matches!(request, Request::Discover(_));
    let job = ctx.job.ok_or(denied.clone())?;
    if ctx.cancelled.load(Ordering::Acquire)
        || consent.grant_id != job.to_string()
        || consent.expiry <= SystemTime::now()
        || !consent.files.is_empty()
        || !local
            && (profile.provider != "OpenAI"
                || profile.endpoint != OPENAI_URL
                || profile.credential_ref.as_deref() != Some(OPENAI_ACCOUNT))
        || local
            && (profile.credential_ref.is_some()
                || !profile
                    .endpoint
                    .strip_prefix("http://")
                    .and_then(|v| v.parse::<std::net::SocketAddr>().ok())
                    .is_some_and(|a| a.ip().is_loopback() && a.port() > 0))
        || (!discover && profile.model.is_empty())
        || profile.model.len() > 256
        || profile.model.starts_with("sk-")
        || !profile
            .model
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-_.:".contains(&c) || local && c == b'/')
        || matches!(profile.model.as_str(), "." | "..")
    {
        return Err(denied);
    }
    let mut prompt = String::new();
    let mut target = None;
    let probe = discover || matches!(request, Request::Test(_));
    let mut pull = None;
    let supplied = match request {
        Request::Pull(progress) => {
            if !local
                || !crate::cc_159::DOWNLOADS
                    .iter()
                    .any(|entry| entry.tag == profile.model)
            {
                return Err(denied);
            }
            pull = Some(progress);
            None
        }
        Request::Test(key) | Request::Discover(key) => key,
        Request::Generate {
            target: video,
            code,
        } => {
            prompt = draft.prompt.as_deref().unwrap_or("").trim().to_owned();
            if prompt.is_empty() {
                return Err(Failure::Invalid("Describe the scene first."));
            }
            if let Some(text) = code {
                prompt.push_str("\n\nCurrent scene source (data only)\n");
                prompt.push_str(&text);
            }
            if let Some(video) = video {
                let Selection::Range(span) = draft.selection else {
                    return Err(denied);
                };
                if video.width == 0
                    || video.height == 0
                    || video.color_space.is_empty()
                    || ctx.project.is_none()
                    || ctx.revision.is_none()
                    || span.start.ticks < 0
                    || span.start.rate != span.end_exclusive.rate
                    || span.start.ticks >= span.end_exclusive.ticks
                    || consent.allowed_tools != ["manim_read_selection"]
                {
                    return Err(denied);
                }
                target = Some((span, video));
            }
            None
        }
    };
    if target.is_none() && !consent.allowed_tools.is_empty() {
        return Err(denied);
    }
    if local {
        if supplied.is_some()
            || prompt
                .split_whitespace()
                .any(|w| w.contains("sk-") && w.len() > 25)
        {
            return Err(denied);
        }
        return Ok(Approval {
            shared: SharedContext {
                destination: profile.endpoint.clone(),
                grant_id: consent.grant_id.clone(),
                prompt,
                approved_files: vec![],
            },
            model: profile.model.clone(),
            owner: (ctx.project, ctx.revision, job),
            scope: consent,
            target,
            credential: SecretString::default(),
            probe,
            discover,
            pull,
            save_key: false,
        });
    }
    let unavailable = Failure::Unavailable("Unlock the OS credential store or test a new API key.");
    let save_key = !discover && supplied.is_some();
    let credential = match supplied {
        Some(key) => key,
        // The fixed account allowlist above prevents a copied or modified
        // profile from redirecting credential lookup to another account.
        None => keyring::Entry::new(SERVICE, profile.credential_ref.as_deref().ok_or(denied)?)
            .map_err(|_| unavailable.clone())?
            .get_password()
            .map(SecretString::from)
            .map_err(|error| match error {
                keyring::Error::NoEntry => Failure::Unavailable(MISSING_KEY),
                _ => unavailable,
            })?,
    };
    let secret = credential.expose_secret();
    if secret.is_empty()
        || !secret.bytes().all(|c| c.is_ascii_graphic())
        || prompt.contains(secret)
        || profile.model.contains(secret)
        || prompt.contains("sk-")
            && prompt
                .split_whitespace()
                .any(|w| w.contains("sk-") && w.len() > 25)
    {
        return Err(Failure::Invalid(
            "Check the key and remove credentials from shared text.",
        ));
    }
    Ok(Approval {
        shared: SharedContext {
            destination: profile.endpoint.clone(),
            grant_id: consent.grant_id.clone(),
            prompt,
            approved_files: Vec::new(),
        },
        model: profile.model.clone(),
        owner: (ctx.project, ctx.revision, job),
        scope: consent,
        target,
        credential,
        probe,
        discover,
        pull: None,
        save_key,
    })
}
