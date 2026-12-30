//! CC-159 · Connect Ollama and an installed Qwen model
//! Assignment: planning/tickets/CC-159.md
//! Prerequisites: CC-157

use creator_contracts::{Failure, TaskContext, domain::*};

/// CC-159. Only these explicit local model choices may trigger a download.
pub struct Download {
    pub tag: &'static str,
    pub label: &'static str,
    revision: Option<&'static str>,
    quantization: &'static str,
    sha256: &'static str,
}

pub const DOWNLOADS: &[Download] = &[
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/DeepSeek-V4-Pro-Qwen3.5-4B-8bit",
        label: "DeepSeek V4 Pro · Qwen3.5 4B · MLX 8bit · 5.2 GB",
        revision: Some("cebb8f22ad2fabab1d2d079df8c5dcc4afd812e5"),
        quantization: "8bit",
        sha256: "1c634218eabae25741eb9d3b716d52e7bcf8ad69ba9d2efec30fd461243d3296",
    },
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/Qwen2.5-Coder-3B-4bit",
        label: "Qwen2.5-Coder 3B Base · MLX 4bit · 1.7 GB",
        revision: Some("529a507eac8bcf5117c34fd5a4e31922ccab9e47"),
        quantization: "4bit",
        sha256: "971e5a4cd9024a6079db3f4d52d817d82af0887a10d210a53628259a3c17aafe",
    },
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/Qwen2.5-Coder-7B-Instruct-4bit",
        label: "Qwen2.5-Coder 7B Instruct · MLX 4bit · 4.3 GB",
        revision: Some("019cc73c45c770444708a6dd8690c66243cc5c80"),
        quantization: "4bit",
        sha256: "56a3d94706833f753e6c6b47ea57af8ef638cd8cc1d74eca1142ba640b26060e",
    },
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/Qwen3.5-4B-4bit",
        label: "Qwen3.5 4B · MLX 4bit · 3.1 GB",
        revision: Some("0e7ffd5c629ef7719d4cbc04069232580bfa9d9c"),
        quantization: "4bit",
        sha256: "5fb9acd0246866381cf8c5c354c6db1019f6498eec4ccb4f5edcc71ffeacb2db",
    },
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/gemma-4-e2b-it-4bit",
        label: "Gemma 4 E2B · MLX 4bit · 3.6 GB",
        revision: Some("238767527555cb75a05732a84dff5d6ba0dd6809"),
        quantization: "4bit",
        sha256: "038e39a37a7667373d2c3991375446b10c96ae1d717a68674870343db376b76e",
    },
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    Download {
        tag: "mlx-community/gemma-4-e4b-it-4bit",
        label: "Gemma 4 E4B · MLX 4bit · 5.2 GB",
        revision: Some("475b9088d29754a3379866cf5aeb6b41acd313c2"),
        quantization: "4bit",
        sha256: "932b8271fc3fe65adcc78b96c10c6268bbfb13e8f67d1358727c0d6ee97e1eff",
    },
    // Single-file conversions. The upstream 7B Q4_K_M is sharded and cannot be pulled.
    Download {
        tag: "hf.co/bartowski/Qwen2.5-Coder-3B-GGUF:Q4_K_M",
        label: "Qwen2.5-Coder 3B Base · Q4_K_M · 1.9 GB",
        revision: None,
        quantization: "Q4_K_M",
        sha256: "bf2cee2051affae926e9a9ef4a62ebd197aec86639b075634faf973fcfd8a10c",
    },
    Download {
        tag: "hf.co/unsloth/Qwen3.5-4B-GGUF:UD-Q4_K_XL",
        label: "Qwen3.5 4B · UD-Q4_K_XL · 3.6 GB",
        revision: None,
        quantization: "Q4_K_M",
        sha256: "b252c5610a42ca82d20fe2a12813e9d069eed89292907e26c783eeb0bc961bc7",
    },
    Download {
        tag: "hf.co/bartowski/Qwen2.5-Coder-7B-Instruct-GGUF:Q4_K_M",
        label: "Qwen2.5-Coder 7B Instruct · Q4_K_M · 4.7 GB",
        revision: None,
        quantization: "Q4_K_M",
        sha256: "1664fccab734674a50763490a8c6931b70e3f2f8ec10031b54806d30e5f956b6",
    },
    // https://huggingface.co/unsloth/gemma-4-E2B-it-GGUF/resolve/main/gemma-4-E2B-it-Q4_1.gguf?download=true
    Download {
        tag: "hf.co/unsloth/gemma-4-E2B-it-GGUF:Q4_1",
        label: "Gemma 4 E2B · Q4_1 · 4.1 GB",
        revision: None,
        quantization: "Q4_1",
        sha256: "685edef66ca3e6a59ff4a7df936aa003dca076c4e6bf0c47db3c45eadb757188",
    },
    Download {
        tag: "hf.co/unsloth/gemma-4-E4B-it-GGUF:Q4_K_M",
        label: "Gemma 4 E4B · Q4_K_M · 6.0 GB",
        revision: None,
        quantization: "Q4_K_M",
        sha256: "85a896a047553e842f25297ee5b031d64ff30147d9c4af17b1e4b394cd1fab87",
    },
    // https://huggingface.co/Jackrong/DeepSeek-V4-Pro-Qwen3.5-4B-MTP-GGUF/resolve/main/DeepSeek-V4-Pro-Qwen3.5-4B-MTP-Q8_0.gguf?download=true
    Download {
        tag: "hf.co/Jackrong/DeepSeek-V4-Pro-Qwen3.5-4B-MTP-GGUF:Q8_0",
        label: "DeepSeek V4 Pro · Qwen3.5 4B MTP · Q8_0 · 5.9 GB",
        revision: None,
        quantization: "Q8_0",
        sha256: "be4ba2e3d20a649a73f0abaedfa87d1db7f37a6a46b36bba129ad598ec33ad37",
    },
];

pub const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:11434";
pub const THINKING: [&str; 3] = ["Auto · accuracy", "On", "Off"];
pub const ACCURACY: [&str; 3] = ["Precise", "Balanced", "Creative"];

/// Display only. No partial text is committed to the scene.
pub enum Generation<'a> {
    Phase(&'static str),
    Segment {
        phase: &'static str,
        prefix: &'a str,
        limit: u64,
    },
    Tokens {
        thinking: bool,
        code: &'a str,
        count: Option<u64>,
    },
}

/// Session controls. Only the app-owned server stops when the editor exits.
#[derive(Default, Clone)]
pub struct LocalOptions {
    pub feed: Option<std::sync::Arc<dyn Fn(Generation<'_>) + Send + Sync>>,
    pub thinking: Option<bool>,
    pub accuracy: usize,
    pub cpu_only: bool,
    pub threads: usize,
    pub memory: u64,
    pub server: std::sync::Arc<tokio::sync::Mutex<Option<tokio::process::Child>>>,
}

/// CC-159 · Connect Ollama and an installed Qwen model
///
/// A local endpoint can offer multiple inference locations and models with different tool support.
///
/// A user can select a compatible installed model and refine scenes offline with preserved history.
///
/// # Implementation checklist
/// - [ ] `CC-159.01` Discover models at the selected endpoint.
/// - [ ] `CC-159.02` Qualify native chat or supported compatible requests.
/// - [ ] `CC-159.03` Retain multi-turn context locally.
/// - [ ] `CC-159.04` Detect cloud execution even through a local service.
/// - [ ] `CC-159.05` Validate tool arguments and fall back to manual preview for unsupported actions.
/// - [ ] `CC-159.06` Report actual memory and loading failures.
///
/// # Required behavior and failure handling
/// Run a supported local model with network disconnected. Attempt a cloud-backed alias under local-only policy and confirm rejection without source loss.
///
/// # Evidence to close
/// Attach a reviewed change, fixture ID, exact build and test invocation, positive and negative results, and a reproducible regression test. Redact user media and secrets.
pub async fn request_ollama_scene_turn(
    ctx: &std::sync::Arc<TaskContext>,
    approval: crate::cc_157::Approval,
    settings: LocalOptions,
) -> Result<ProviderTurn, Failure> {
    use crate::cc_154::{Host, authorize_animation_call};
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use std::{
        sync::atomic::Ordering,
        time::{Duration, SystemTime},
    };
    let invalid = Failure::Invalid("Invalid or incomplete Ollama reply. Your source is unchanged.");
    let offline =
        Failure::Unavailable("Cannot reach Ollama. Start Ollama and check the local address.");
    let stopped = Failure::Cancelled("Ollama request stopped or expired. Your draft is unchanged.");
    let denied =
        Failure::Invalid("Select an installed local model. Cloud and remote aliases are disabled.");
    let live = || {
        !ctx.cancelled.load(Ordering::Acquire)
            && approval.scope.expiry > SystemTime::now()
            && (ctx.project, ctx.revision, ctx.job)
                == (approval.owner.0, approval.owner.1, Some(approval.owner.2))
            && approval.shared.grant_id == approval.scope.grant_id
    };
    let base = &approval.shared.destination;
    if base == crate::cc_157::OPENAI_URL || !live() {
        return Err(denied);
    }
    let model = &approval.model;
    let source_text = |message: &Value| -> Result<String, Failure> {
        let text = message["content"].as_str().ok_or(invalid.clone())?.trim();
        let source = text
            .strip_prefix("```python")
            .or_else(|| text.strip_prefix("```py"))
            .or_else(|| text.strip_prefix("```"))
            .and_then(|v| v.strip_suffix("```"))
            .unwrap_or(text)
            .trim();
        if source.is_empty()
            || source.len() > 1024 * 1024
            || source.contains('\0')
            || source.contains("```")
        {
            return Err(invalid.clone());
        }
        Ok(source.to_owned())
    };
    let mut messages = if approval.probe {
        vec![json!({"role":"user","content":"Reply OK"})]
    } else {
        vec![
            json!({"role":"system","content":crate::cc_158::MANIM_SYSTEM_PROMPT}),
            json!({"role":"user","content":approval.shared.prompt}),
        ]
    };
    let coder = model.to_ascii_lowercase().contains("coder");
    let precise = settings.accuracy == 0;
    let temperature = match settings.accuracy {
        0 if coder => 0.0,
        0 => 0.1,
        2 => 0.8,
        _ => 0.4,
    };
    // HF's Ollama registry only serves GGUF. Keep MLX snapshots in their
    // own cache and never forward these tags or prompts to the HTTP endpoint.
    if model.to_ascii_lowercase().starts_with("mlx-community/") {
        let entry = DOWNLOADS
            .iter()
            .find(|e| e.tag == model)
            .ok_or(denied.clone())?;
        let revision = entry.revision.ok_or(denied.clone())?;
        let home = std::env::var_os("HOME")
            .map(std::path::PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or(offline.clone())?;
        let cache = home.join("Library/Application Support/Nexyra/MLX");
        let inventory = || {
            DOWNLOADS
                .iter()
                .filter_map(|e| {
                    let folder = cache.join(e.revision?);
                    (folder.join("verified").is_file()
                        && folder.join("model.safetensors").is_file())
                    .then(|| e.tag.to_owned())
                })
                .collect::<Vec<_>>()
        };
        if approval.discover {
            return Ok(ProviderTurn {
                available_models: inventory(),
                usage_tokens: None,
                requested: vec![],
                message: "Local MLX model list refreshed.".into(),
            });
        }
        if settings.cpu_only && approval.pull.is_none() {
            return Err(Failure::Unavailable(
                "CPU-only mode is active. Select a GGUF model or change Settings → Performance.",
            ));
        }
        let unavailable = Failure::Unavailable(
            "The Apple MLX runtime is unavailable. Select a GGUF model or update the app.",
        );
        let exe = std::env::current_exe().map_err(|_| unavailable.clone())?;
        let packs = exe
            .parent()
            .filter(|p| p.ends_with("Contents/MacOS"))
            .and_then(std::path::Path::parent)
            .map(|p| p.join("Resources/runtimes"))
            .unwrap_or_else(|| exe.with_file_name("runtimes"));
        let pack = packs.join("macos-aarch64/manimgl-1.7.2");
        let python = pack.join("bin/python3.13");
        if !python.is_file()
            || python.is_symlink()
            || !pack
                .join("lib/python3.13/site-packages/mlx_lm/generate.py")
                .is_file()
        {
            return Err(unavailable);
        }
        let pull = approval.pull.is_some();
        let job = json!({"model":model,"digest":entry.sha256,"revision":revision,"pull":pull,
            "probe":approval.probe,"messages":messages,"think":settings.thinking.or(precise.then_some(true)),
            "temperature":temperature,"memory":settings.memory});
        if let Some(progress) = &approval.pull
            && let Ok(mut note) = progress.lock()
        {
            *note = format!(
                "Downloading and verifying {} from Hugging Face…",
                entry.label
            );
        }
        use std::process::Stdio;
        use tokio::io::AsyncWriteExt;
        let mut worker = tokio::process::Command::new(python)
            .args(["-IB", "-c", include_str!("cc_159_mlx.py")])
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .env("HF_HUB_OFFLINE", if pull { "0" } else { "1" })
            .env("HF_HUB_DISABLE_IMPLICIT_TOKEN", "1")
            .env("HF_HUB_DISABLE_TELEMETRY", "1")
            .env("TOKENIZERS_PARALLELISM", "false")
            .env("OMP_NUM_THREADS", settings.threads.to_string())
            .current_dir(&pack)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .map_err(|_| unavailable.clone())?;
        if let Some(feed) = &settings.feed {
            feed(Generation::Segment {
                phase: "Loading MLX and processing prompt",
                prefix: "",
                limit: 8192,
            });
        }
        let run = async {
            worker
                .stdin
                .take()
                .ok_or(invalid.clone())?
                .write_all(job.to_string().as_bytes())
                .await
                .map_err(|_| unavailable.clone())?;
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut lines = BufReader::new(worker.stdout.take().ok_or(invalid.clone())?).lines();
            let mut result = None;
            let mut size = 0usize;
            let mut generated = 0;
            while let Some(line) = lines.next_line().await.map_err(|_| invalid.clone())? {
                size += line.len();
                if size > 16 << 20 {
                    return Err(invalid.clone());
                }
                let event: Value = serde_json::from_str(&line).map_err(|_| invalid.clone())?;
                if let Some(delta) = event["delta"].as_str() {
                    if let Some(feed) = &settings.feed {
                        let total = event["generated"].as_u64().ok_or(invalid.clone())?;
                        let count = total.checked_sub(generated).ok_or(invalid.clone())?;
                        generated = total;
                        feed(Generation::Tokens {
                            thinking: delta.is_empty(),
                            code: delta,
                            count: Some(count),
                        });
                    }
                } else {
                    result = Some(event);
                }
            }
            Ok::<_, Failure>((
                worker.wait().await.map_err(|_| unavailable.clone())?,
                result,
            ))
        };
        tokio::pin!(run);
        let (status, output) = loop {
            if !live() {
                return Err(stopped);
            }
            tokio::select! {result=&mut run=>break result?,_=tokio::time::sleep(Duration::from_millis(150))=>{}}
        };
        if !status.success() {
            return Err(match status.code() {
                Some(3) => Failure::Invalid("MLX file verification failed. Retry the download."),
                Some(4) => Failure::Unavailable("Download this MLX model in Settings → AI first."),
                Some(6) => Failure::Unavailable(
                    "This MLX model exceeds the current RAM budget. Select a smaller model.",
                ),
                Some(7) => {
                    Failure::Invalid("MLX reached the response limit. Request a shorter animation.")
                }
                Some(8) => Failure::Invalid(
                    "This model template omitted the Manim instructions. Choose another model.",
                ),
                _ if pull => Failure::Unavailable(
                    "MLX download interrupted. Check disk space and internet access, then retry.",
                ),
                _ => unavailable.clone(),
            });
        }
        if pull {
            return Ok(ProviderTurn {
                available_models: inventory(),
                usage_tokens: None,
                requested: vec![],
                message: "MLX model installed and verified. Test the connection to load it.".into(),
            });
        }
        let result = output.ok_or(invalid.clone())?;
        if approval.probe {
            return Ok(ProviderTurn {
                available_models: inventory(),
                usage_tokens: None,
                requested: vec![],
                message: if result["thinking"] == true {
                    "Local MLX verified. Thinking is supported."
                } else {
                    "Local MLX verified. No thinking controls reported."
                }
                .into(),
            });
        }
        return Ok(ProviderTurn {
            available_models: inventory(),
            usage_tokens: result["tokens"].as_u64(),
            requested: vec![],
            message: source_text(&result)?,
        });
    }
    if let Some(feed) = &settings.feed {
        feed(Generation::Phase("Connecting to Ollama"));
    }
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(4))
        .read_timeout(Duration::from_secs(240))
        .build()
        .map_err(|_| offline.clone())?;
    // Reuse existing services. Only start an installed CLI on the default
    // loopback address, never for a user-managed port or an HTTP error.
    if base == DEFAULT_ENDPOINT {
        let mut server = settings.server.lock().await;
        if let Err(error) = client
            .get(format!("{base}/api/version"))
            .timeout(Duration::from_secs(2))
            .send()
            .await
        {
            if !error.is_connect() || !live() {
                return Err(offline);
            }
            if server
                .as_mut()
                .is_none_or(|child| !matches!(child.try_wait(), Ok(None)))
            {
                use std::{path::PathBuf, process::Stdio};
                let exe = std::env::current_exe().map_err(|_| offline.clone())?;
                let dir = exe.parent().ok_or(offline.clone())?;
                let root = if dir.ends_with("Contents/MacOS") {
                    dir.parent().ok_or(offline.clone())?.join("Resources")
                } else {
                    dir.to_owned()
                };
                let manifest = root.join("runtime-manifest.json");
                let bundled = manifest.exists() || dir.ends_with("Contents/MacOS");
                let cli = if bundled {
                    // A packaged app never executes an arbitrary PATH entry
                    // when its runtime is missing or damaged.
                    let damaged = Failure::Unavailable(
                        "Bundled Ollama verification failed. Repair or reinstall the application.",
                    );
                    let relative = if cfg!(windows) {
                        "runtimes/windows-x86_64/ollama/ollama.exe"
                    } else if cfg!(target_os = "macos") {
                        "runtimes/macos-aarch64/ollama/ollama"
                    } else {
                        "runtimes/linux-x86_64/ollama/bin/ollama"
                    };
                    let cli = root.join(relative);
                    let file = cli.clone();
                    let checked = tokio::task::spawn_blocking(move || -> Option<bool> {
                        if manifest.is_symlink()
                            || manifest.metadata().ok()?.len() > 32 << 20
                            || file.is_symlink()
                        {
                            return None;
                        }
                        let inventory: Value =
                            serde_json::from_slice(&std::fs::read(manifest).ok()?).ok()?;
                        let record = inventory["files"]
                            .as_array()?
                            .iter()
                            .find(|entry| entry["path"] == relative)?;
                        let mut hasher = Sha256::new();
                        let mut reader = std::fs::File::open(file).ok()?;
                        if reader.metadata().ok()?.len() != record["size"].as_u64()? {
                            return None;
                        }
                        std::io::copy(&mut reader, &mut hasher).ok()?;
                        Some(format!("{:x}", hasher.finalize()) == record["sha256"].as_str()?)
                    })
                    .await
                    .map_err(|_| damaged.clone())?;
                    if checked != Some(true) {
                        return Err(damaged);
                    }
                    cli
                } else {
                    let mut paths = Vec::<PathBuf>::new();
                    #[cfg(target_os = "macos")]
                    paths.push("/Applications/Ollama.app/Contents/Resources/ollama".into());
                    #[cfg(windows)]
                    if let Some(root) = std::env::var_os("LOCALAPPDATA") {
                        paths.push(PathBuf::from(root).join("Programs/Ollama/ollama.exe"));
                    }
                    #[cfg(unix)]
                    if let Some(home) = std::env::var_os("HOME") {
                        paths.push(PathBuf::from(home).join(".local/bin/ollama"));
                    }
                    if let Some(path) = std::env::var_os("PATH") {
                        paths.extend(std::env::split_paths(&path).map(|dir| {
                            dir.join(if cfg!(windows) {
                                "ollama.exe"
                            } else {
                                "ollama"
                            })
                        }));
                    }
                    paths
                        .into_iter()
                        .find(|p| p.is_absolute() && p.is_file())
                        .ok_or(Failure::Unavailable(
                            "Install Ollama on this device, then choose Load models.",
                        ))?
                };
                if !live() {
                    return Err(stopped);
                }
                let mut cmd = tokio::process::Command::new(&cli);
                if bundled && root.join("cuda").is_dir() {
                    let variable = if cfg!(windows) {
                        "PATH"
                    } else {
                        "LD_LIBRARY_PATH"
                    };
                    let mut dirs = vec![root.join("cuda")];
                    if let Some(search) = std::env::var_os(variable) {
                        dirs.extend(std::env::split_paths(&search).filter(|p| p.is_absolute()));
                    }
                    cmd.env(
                        variable,
                        std::env::join_paths(dirs).map_err(|_| offline.clone())?,
                    );
                }
                #[cfg(windows)]
                cmd.creation_flags(0x08000000);
                *server = Some(
                    cmd.arg("serve")
                        .current_dir(cli.parent().ok_or(offline.clone())?)
                        .env("OLLAMA_HOST", "127.0.0.1:11434")
                        .env("OLLAMA_NO_CLOUD", "1")
                        .env("OLLAMA_NUM_PARALLEL", "1")
                        .env_remove("OPENAI_API_KEY")
                        .stdin(Stdio::null())
                        .stdout(Stdio::null())
                        .stderr(Stdio::null())
                        .kill_on_drop(true)
                        .spawn()
                        .map_err(|_| {
                            Failure::Unavailable("Could not start Ollama. Check its installation.")
                        })?,
                );
            }
            let ready = async {
                while live() {
                    if client
                        .get(format!("{base}/api/version"))
                        .send()
                        .await
                        .is_ok_and(|r| r.status().is_success())
                    {
                        return Ok(());
                    }
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                Err(stopped.clone())
            };
            tokio::time::timeout(Duration::from_secs(15), ready)
                .await
                .map_err(|_| offline.clone())??;
        }
    }
    let local = |v: &Value| {
        ["remote_host", "remote_model"]
            .iter()
            .all(|k| v.get(*k).is_none_or(|s| s.is_null() || s == ""))
    };

    let request = async |route: &str, body: Option<Value>, prior: &str| -> Result<Value, Failure> {
        let url = format!("{base}/api/{route}");
        let req = if let Some(payload) = body {
            client.post(url).json(&payload)
        } else {
            client.get(url)
        };
        let fetch = async {
            let mut response = req.send().await.map_err(|_| offline.clone())?;
            let streaming = route == "chat" && !approval.probe && response.status().is_success();
            let mut buf = Vec::new();
            let mut content = String::new();
            let mut seam = true;
            let mut pending = String::new();
            let mut thinking = String::new();
            let mut calls = Vec::new();
            let mut done = None;
            let mut total = 0usize;
            loop {
                let part = response.chunk().await.map_err(|_| offline.clone())?;
                let eof = part.is_none();
                let bytes = part.as_deref().unwrap_or(b"\n");
                total += bytes.len();
                if total > if streaming { 32 << 20 } else { 4 << 20 } {
                    return Err(invalid.clone());
                }
                buf.extend_from_slice(bytes);
                if streaming {
                    let mut consumed = 0;
                    for line in buf.split_inclusive(|b| *b == b'\n') {
                        if !line.ends_with(b"\n") {
                            break;
                        }
                        consumed += line.len();
                        if line.iter().all(u8::is_ascii_whitespace) {
                            continue;
                        }
                        let mut event: Value =
                            serde_json::from_slice(line).map_err(|_| invalid.clone())?;
                        if event.get("error").is_some() {
                            done = Some(event);
                            break;
                        }
                        if !local(&event) || event["message"]["role"] != "assistant" {
                            return Err(denied.clone());
                        }
                        let message = &event["message"];
                        let reason = message["thinking"].as_str().unwrap_or_default();
                        let delta = message["content"].as_str().unwrap_or_default();
                        let count = event["logprobs"]
                            .as_array()
                            .filter(|list| !list.is_empty())
                            .map(|list| list.len() as u64);
                        if !reason.is_empty() {
                            thinking.push_str(reason);
                        }
                        if let Some(tools) = message["tool_calls"].as_array() {
                            calls.extend(tools.iter().cloned());
                            if calls.len() > 1 {
                                return Err(invalid.clone());
                            }
                        }
                        if prior.len() + content.len() + pending.len() + delta.len() > 1 << 20
                            || thinking.len() > 2 << 20
                            || delta.contains('\0')
                        {
                            return Err(invalid.clone());
                        }
                        // Hold only ambiguous first lines and Markdown fences at
                        // a continuation seam. Never trim Python indentation.
                        pending.push_str(delta);
                        let before = content.len();
                        while !pending.is_empty() {
                            let line = pending.split_inclusive('\n').next().unwrap();
                            let bare = line.trim();
                            let partial = !line.ends_with('\n') && event["done"] != true;
                            if partial
                                && ((seam && !prior.is_empty())
                                    || bare.is_empty()
                                    || bare.starts_with('`'))
                            {
                                break;
                            }
                            if matches!(bare, "```python" | "```py" | "```")
                                || (seam && bare.is_empty())
                            {
                                pending.drain(..line.len());
                                continue;
                            }
                            if seam && !prior.is_empty() {
                                // Drop a repeated suffix, including several lines
                                // echoed by the model. Refuse a restarted script.
                                if prior.ends_with(line) {
                                    pending.drain(..line.len());
                                    continue;
                                }
                                if let Some(pos) = prior.rfind(line) {
                                    let tail = &prior[pos..];
                                    if pending.starts_with(tail) {
                                        pending.drain(..tail.len());
                                        continue;
                                    }
                                    if tail.starts_with(&pending) && event["done"] != true {
                                        break;
                                    }
                                }
                                if bare.starts_with("from manimlib import")
                                    || bare.starts_with("class ")
                                {
                                    return Err(Failure::Invalid(
                                        "Ollama restarted the script instead of continuing. Your source is unchanged.",
                                    ));
                                }
                            }
                            seam = false;
                            content.push_str(line);
                            pending.drain(..line.len());
                        }
                        if (!delta.is_empty()
                            || !reason.is_empty()
                            || count.is_some()
                            || content.len() > before)
                            && let Some(feed) = &settings.feed
                        {
                            feed(Generation::Tokens {
                                thinking: !reason.is_empty() && delta.is_empty(),
                                code: &content[before..],
                                count,
                            });
                        }
                        if event["done"] == true {
                            event["message"]["content"] = json!(content);
                            if !calls.is_empty() {
                                event["message"]["tool_calls"] = json!(calls);
                                event["message"]["thinking"] = json!(thinking);
                                if let Some(feed) = &settings.feed {
                                    feed(Generation::Phase("Reading the selected range"));
                                }
                            }
                            done = Some(event);
                            break;
                        }
                    }
                    buf.drain(..consumed);
                }
                if done.is_some() || eof {
                    break;
                }
            }
            let data: Value = if streaming {
                done.ok_or(invalid.clone())?
            } else {
                serde_json::from_slice(&buf).map_err(|_| invalid.clone())?
            };
            if !response.status().is_success() || data.get("error").is_some() {
                let reason = data["error"]
                    .as_str()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                return Err(
                    if reason.contains("memory") || reason.contains("out of vram") {
                        Failure::Unavailable(
                            "Ollama ran out of memory. Free memory or choose a smaller model.",
                        )
                    } else if reason.contains("context") || reason.contains("too long") {
                        Failure::Unavailable(
                            "The full Manim instructions and request exceed this model’s context. Shorten the request or choose a larger context model.",
                        )
                    } else if reason.contains("tool") {
                        Failure::Unavailable(
                            "This model cannot use tools. Disable range sharing or use Manual preview.",
                        )
                    } else {
                        Failure::Unavailable(
                            "Ollama could not load or run this model. Check its installation and try another model.",
                        )
                    },
                );
            }
            Ok(data)
        };
        tokio::pin!(fetch);
        loop {
            if !live() {
                return Err(stopped.clone());
            }
            tokio::select! {result=&mut fetch=>return result,_=tokio::time::sleep(Duration::from_millis(80))=>{}}
        }
    };
    if let Some(progress) = &approval.pull {
        // Only an explicit Settings action can obtain this grant. Ollama owns
        // the transfer, content verification, cache and resumable layers.
        let interrupted = Failure::Unavailable("Ollama download interrupted. Retry to resume.");
        let mut response = client
            .post(format!("{base}/api/pull"))
            .json(&json!({"model":model,"stream":true}))
            .send()
            .await
            .map_err(|_| offline.clone())?;
        let mut pending = Vec::new();
        let mut complete = false;
        while !complete {
            if !live() {
                return Err(stopped);
            }
            let chunk = response.chunk().await.map_err(|_| interrupted.clone())?;
            // Process bounded NDJSON records even across arbitrary HTTP chunks.
            let bytes = chunk.as_deref().unwrap_or(b"\n");
            for part in bytes.split_inclusive(|b| *b == b'\n') {
                if pending.len() + part.len() > 65536 {
                    return Err(invalid);
                }
                pending.extend_from_slice(part);
                if !pending.ends_with(b"\n") {
                    continue;
                }
                if pending.iter().all(u8::is_ascii_whitespace) {
                    pending.clear();
                    continue;
                }
                let event: Value = serde_json::from_slice(&pending).map_err(|_| invalid.clone())?;
                pending.clear();
                if let Some(error) = event["error"].as_str() {
                    let reason = error.to_ascii_lowercase();
                    return Err(Failure::Unavailable(
                        if reason.contains("disk") || reason.contains("space") {
                            "Ollama needs more free disk space. Free space and retry."
                        } else if reason.contains("version") || reason.contains("upgrade") {
                            "Update Ollama to support this model and retry."
                        } else {
                            "Ollama could not download this model. Check internet access and retry."
                        },
                    ));
                }
                if !response.status().is_success() {
                    return Err(interrupted);
                }
                let status = event["status"].as_str().ok_or(invalid.clone())?;
                let note = match status {
                    "success" => {
                        complete = true;
                        "Checking the installed model…".into()
                    }
                    "verifying sha256 digest" => "Verifying model files…".into(),
                    "writing manifest" => "Saving model in Ollama…".into(),
                    _ => match event["total"].as_u64().filter(|n| *n > 0) {
                        Some(total) => {
                            let done = event["completed"].as_u64().unwrap_or(0).min(total);
                            format!(
                                "Downloading model file · {:.0}% · {:.1} of {:.1} MB",
                                100. * done as f64 / total as f64,
                                done as f64 / 1e6,
                                total as f64 / 1e6
                            )
                        }
                        None => "Preparing model files…".into(),
                    },
                };
                if let Ok(mut current) = progress.lock() {
                    *current = note;
                }
            }
            if chunk.is_none() && !complete {
                return Err(interrupted);
            }
        }
    }
    let tags = request("tags", None, "").await?;
    let available_models: Vec<String> = tags["models"]
        .as_array()
        .ok_or(invalid.clone())?
        .iter()
        .filter(|m| local(m) && m["size"].as_u64().is_some_and(|n| n > 0))
        .filter_map(|m| m["name"].as_str())
        .filter(|name| {
            !name.to_lowercase().contains("cloud")
                && !name.to_ascii_lowercase().starts_with("mlx-community/")
        })
        .map(str::to_owned)
        .collect();
    if approval.discover && available_models.is_empty() {
        return Ok(ProviderTurn {
            available_models,
            usage_tokens: None,
            requested: vec![],
            message: "Ollama is running. Choose a model to download from Hugging Face.".into(),
        });
    }
    if available_models.is_empty() {
        return Err(Failure::Unavailable(
            "No local models found. Download a model in Settings → AI.",
        ));
    }
    if approval.discover {
        return Ok(ProviderTurn {
            available_models,
            usage_tokens: None,
            requested: vec![],
            message: "Choose an installed Ollama model.".into(),
        });
    }
    if !available_models
        .iter()
        .any(|name| name.eq_ignore_ascii_case(model))
    {
        return Err(denied);
    }
    let details = request("show", Some(json!({"model":model})), "").await?;
    let capabilities = details["capabilities"].as_array().ok_or(denied.clone())?;
    if !local(&details)
        || !details["model_info"]
            .as_object()
            .is_some_and(|v| !v.is_empty())
        || !capabilities.contains(&json!("completion"))
    {
        return Err(denied);
    }
    if let Some(expected) = DOWNLOADS
        .iter()
        .find(|entry| entry.tag.eq_ignore_ascii_case(model))
    {
        // Ollama verifies each layer during the pull. Check the FROM blob,
        // separately from the template or optional vision projector digest.
        let source = details["modelfile"]
            .as_str()
            .and_then(|text| text.lines().find_map(|line| line.strip_prefix("FROM ")))
            .map(|path| {
                path.trim()
                    .trim_matches('"')
                    .rsplit(['/', '\\'])
                    .next()
                    .unwrap_or_default()
            });
        if details["details"]["format"] != "gguf"
            || details["details"]["quantization_level"] != expected.quantization
            || source.and_then(|blob| blob.strip_prefix("sha256-")) != Some(expected.sha256)
        {
            return Err(Failure::Invalid(
                "The installed GGUF does not match the requested model. It was not selected.",
            ));
        }
    }
    if approval.pull.is_some() {
        return Ok(ProviderTurn {
            available_models,
            usage_tokens: None,
            requested: vec![],
            message: "Model installed and selected. Test the connection to load it.".into(),
        });
    }
    let dispatch = |call: Option<(&ToolInvocation, &Value)>| {
        let (span, video) = approval.target.as_ref().ok_or(invalid.clone())?;
        let db = rusqlite::Connection::open_in_memory().map_err(|_| offline.clone())?;
        let revision = ctx.revision.ok_or(invalid.clone())?;
        let timeline = crate::cc_164::Timeline {
            id: "timeline",
            revision,
            selection_id: None,
            range: Some(*span),
            selected: &[],
            width: video.width,
            height: video.height,
            rate: video.fps,
            color_profile_id: &video.color_space,
            scopes: &[],
        };
        authorize_animation_call(
            ctx,
            &Host {
                principal: "animation.ollama",
                session: None,
                project: ctx.project.ok_or(invalid.clone())?,
                revision,
                scope: &approval.scope,
                current: &live,
                archive: &db,
                registry: &db,
                pins: &Default::default(),
                projects: &Default::default(),
                selection: Some(&timeline),
                assets: &Default::default(),
            },
            call,
        )
    };
    // Model-specific controls come from /show, including older Ollama
    // versions which expose only the thinking capability.
    let values = details["thinking"]["values"].as_array();
    let supports_thinking = values.map_or_else(
        || capabilities.contains(&json!("thinking")),
        |v| v.iter().any(|level| level == true || level.is_string()),
    );
    let think = settings
        .thinking
        .or(precise.then_some(true))
        .filter(|_| supports_thinking)
        .map(|on| {
            if on
                && let Some(levels) = values
                && !levels.contains(&json!(true))
                && let Some(high) = levels.iter().find(|v| *v == "high")
            {
                return high.clone();
            }
            json!(on)
        });
    let mut options = json!({"num_thread":settings.threads.max(1)});
    if settings.cpu_only {
        options["num_gpu"] = json!(0);
    }
    if approval.probe {
        options["num_predict"] = json!(4);
    } else {
        options["temperature"] = json!(temperature);
        if precise {
            options["top_p"] = json!(if coder { 0.9 } else { 0.95 });
            options["top_k"] = json!(if coder { 20 } else { 40 });
        }
        // Respect the actual model context and the available host budget.
        // Leave GPU offload selection to Ollama unless CPU was requested.
        let info = &details["model_info"];
        let arch = info["general.architecture"].as_str().unwrap_or("");
        let limit = info[format!("{arch}.context_length")]
            .as_u64()
            .unwrap_or(32768);
        let bytes = tags["models"]
            .as_array()
            .and_then(|rows| {
                rows.iter().find(|m| {
                    m["name"]
                        .as_str()
                        .is_some_and(|s| s.eq_ignore_ascii_case(model))
                })
            })
            .and_then(|m| m["size"].as_u64())
            .unwrap_or(0);
        let spare = settings.memory.saturating_sub(bytes);
        let window = limit.min(if spare >= 6 << 30 {
            32768
        } else if spare >= 2 << 30 {
            16384
        } else {
            8192
        });
        // Limit the runner itself. Text estimates only choose the earlier
        // handoff point, never authorize a larger context or silent eviction.
        options["num_ctx"] = json!(window * 92 / 100);
    }
    let mut requested = Vec::new();
    let mut usage = Some(0u64);
    let mut assembled = String::new();
    let mut turns = 0usize;
    let mut system_tokens = crate::cc_158::MANIM_SYSTEM_PROMPT.len().div_ceil(4) as u64;
    let mut selection = String::new();
    loop {
        let mut payload = json!({"model":model,"stream":!approval.probe,"messages":messages});
        if let Some(value) = &think {
            payload["think"] = value.clone();
        }
        if assembled.is_empty()
            && requested.is_empty()
            && approval.target.is_some()
            && capabilities.contains(&json!("tools"))
        {
            payload["tools"] = Value::Array(
                dispatch(None)?
                    .as_array()
                    .ok_or(invalid.clone())?
                    .iter()
                    .map(|v| json!({"type":"function","function":v}))
                    .collect(),
            );
        }
        if !approval.probe {
            let budget = options["num_ctx"].as_u64().ok_or(invalid.clone())?;
            let extra = payload
                .get("tools")
                .map_or(0, |tools| tools.to_string().len());
            // Estimate variable input separately. Tool calls and template
            // overhead count against the same budget as generated tokens.
            let input = messages
                .iter()
                .skip(1)
                .map(|m| {
                    if m.get("tool_calls").is_some() {
                        m.to_string().len()
                    } else {
                        m["content"].as_str().unwrap_or("").len()
                    }
                })
                .sum::<usize>()
                + extra;
            let available = budget.saturating_sub(system_tokens + (input as u64).div_ceil(3) + 128);
            if available < 128 {
                return Err(Failure::Unavailable(
                    "The full Manim prompt and request leave too little context. Shorten the request or choose a larger context model.",
                ));
            }
            let predict = available.min(16384);
            options["num_predict"] = json!(predict);
            payload["shift"] = json!(false);
            payload["truncate"] = json!(false);
            payload["logprobs"] = json!(true);
            if supports_thinking
                && settings.thinking.is_none()
                && (predict < 1536 || !assembled.is_empty())
            {
                payload["think"] = json!(false);
            }
            if let Some(feed) = &settings.feed {
                feed(Generation::Segment {
                    phase: if assembled.is_empty() {
                        "Loading model and processing prompt"
                    } else {
                        "Continuing Python"
                    },
                    prefix: &assembled,
                    limit: predict,
                });
            }
        }
        payload["options"] = options.clone();
        let reply = request("chat", Some(payload), &assembled).await?;
        if !live() {
            return Err(stopped);
        }
        if !local(&reply) {
            return Err(denied);
        }
        if reply["done"] != true || reply["message"]["role"] != "assistant" {
            return Err(invalid);
        }
        if approval.probe {
            return Ok(ProviderTurn {
                available_models,
                usage_tokens: None,
                requested,
                message: if supports_thinking {
                    "Local Ollama chat verified. Thinking is supported."
                } else {
                    "Local Ollama chat verified. This model reports no thinking controls."
                }
                .into(),
            });
        }

        usage = usage.and_then(|n| {
            n.checked_add(reply["prompt_eval_count"].as_u64()?)?
                .checked_add(reply["eval_count"].as_u64()?)
        });
        let message = &reply["message"];
        if let Some(calls) = message
            .get("tool_calls")
            .filter(|v| !v.is_null() && **v != json!([]))
        {
            let manual = Failure::Invalid(
                "Unsupported tool request. Use Manual preview. No edits were applied.",
            );
            let [call] = calls.as_array().ok_or(manual.clone())?.as_slice() else {
                return Err(manual);
            };
            if !assembled.is_empty()
                || reply["done_reason"] == "length"
                || !requested.is_empty()
                || approval.target.is_none()
                || !capabilities.contains(&json!("tools"))
                || call["function"]["name"] != "manim_read_selection"
            {
                return Err(manual);
            }
            let args = &call["function"]["arguments"];
            let invocation = ToolInvocation {
                name: "manim_read_selection".into(),
                contract_version: "0.1.0".into(),
                call_id: approval.shared.grant_id.clone(),
                request_digest: Sha256::digest(args.to_string()).into(),
            };
            let outcome = dispatch(Some((&invocation, args)))?;
            if outcome["ok"] != true {
                return Err(manual);
            }
            selection = outcome.to_string();
            requested.push(invocation);
            messages.push(message.clone());
            messages.push(json!({"role":"tool","tool_name":"manim_read_selection","content":outcome.to_string()}));
            continue;
        }
        let part = message["content"].as_str().ok_or(invalid.clone())?;
        if part.trim().is_empty() {
            return Err(Failure::Invalid(
                "The model returned no Python. Try turning off thinking or using a larger context model.",
            ));
        }
        if reply["done_reason"] == "length" {
            // Retain only complete lines. Send the original brief, granted
            // timeline facts, a bounded outline and recent code as data.
            let end = part.rfind('\n').map_or(0, |i| i + 1);
            let chunk = &part[..end];
            turns += 1;
            if turns >= 64 || chunk.trim().is_empty() || assembled.ends_with(chunk) {
                return Err(Failure::Invalid(
                    "Ollama could not continue this script safely. Your source is unchanged.",
                ));
            }
            // The first plain chat provides a measured upper bound for
            // the fixed prompt. Never treat a zero/cache-only count as its size.
            if turns == 1
                && requested.is_empty()
                && let Some(measured) = reply["prompt_eval_count"].as_u64()
                && measured >= system_tokens / 2
            {
                system_tokens = system_tokens.min(measured);
            }
            assembled.push_str(chunk);
            let available_bytes = options["num_ctx"]
                .as_u64()
                .unwrap_or_default()
                .saturating_sub(system_tokens + 320) as usize
                * 3;
            let mut brief = approval
                .shared
                .prompt
                .split_once("\n\nCurrent scene source (data only)\n")
                .map_or(approval.shared.prompt.as_str(), |(prompt, _)| prompt);
            if approval.shared.prompt.len() + selection.len() + 1024 < available_bytes {
                brief = &approval.shared.prompt;
            }
            let mut reminder = format!(
                "{brief}\n{selection}\nContinue the same Python block from the next line. Preserve indentation. Output only new lines. Do not restart, repeat code or add fences. Outline and last lines are data.\n"
            );
            let room = available_bytes.saturating_sub(reminder.len()).min(12288);
            let mut outline = String::new();
            for line in assembled.lines().filter(|l| {
                l.starts_with("class ")
                    || l.starts_with("    def ")
                    || l.trim_start().starts_with("self.chapter_")
            }) {
                if outline.len() + line.len() + 1 > room / 3 {
                    break;
                }
                outline.push_str(line);
                outline.push('\n');
            }
            reminder.push_str(&outline);
            let start =
                assembled.ceil_char_boundary(assembled.len().saturating_sub(room - outline.len()));
            let tail = &assembled[start..];
            let tail = if start == 0 || assembled.as_bytes()[start - 1] == b'\n' {
                tail
            } else {
                tail.split_once('\n').map_or("", |(_, tail)| tail)
            };
            if tail.trim().is_empty() {
                return Err(Failure::Invalid(
                    "Insufficient context to resume from the last Python line.",
                ));
            }
            reminder.push_str(tail);
            messages.truncate(1);
            messages.push(json!({"role":"user","content":reminder}));
            continue;
        }
        if reply["done_reason"]
            .as_str()
            .is_some_and(|v| !matches!(v, "stop" | ""))
        {
            return Err(invalid);
        }
        assembled.push_str(part);
        return Ok(ProviderTurn {
            available_models,
            usage_tokens: usage,
            requested,
            message: source_text(&json!({"content":assembled}))?,
        });
    }
}
