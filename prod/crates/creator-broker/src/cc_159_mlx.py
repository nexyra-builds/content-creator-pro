"""CC-159. Fixed Apple Silicon text worker. User input is JSON on stdin."""
import hashlib
import json
from pathlib import Path
import sys

job = json.load(sys.stdin)
root = Path.home() / "Library/Application Support/Nexyra/MLX"
folder = root / job["revision"]
weights = folder / "model.safetensors"
if job["pull"]:
    from huggingface_hub import snapshot_download

    snapshot_download(
        repo_id=job["model"], revision=job["revision"], local_dir=folder,
        token=False, max_workers=2,
        allow_patterns=[
            "model.safetensors", "model.safetensors.index.json", "config.json",
            "tokenizer.json", "tokenizer_config.json", "special_tokens_map.json",
            "added_tokens.json", "vocab.json", "merges.txt", "chat_template.jinja",
            "generation_config.json",
        ],
    )
    with weights.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != job["digest"]:
            weights.unlink()
            sys.exit(3)
    # Incomplete downloads are never considered installed.
    (folder / "verified").write_text(job["digest"], encoding="ascii")
    sys.exit(0)

if (not weights.is_file() or not (folder / "verified").is_file()
        or (folder / "verified").read_text(encoding="ascii") != job["digest"]):
    sys.exit(4)

import mlx.core as mx
from mlx_lm import load, stream_generate
from mlx_lm.sample_utils import make_sampler
from mlx_lm.generate import make_text_state_machine, TextStateMachine

if not mx.metal.is_available():
    sys.exit(5)
if job["memory"]:
    if weights.stat().st_size >= job["memory"]:
        sys.exit(6)
    mx.set_memory_limit(job["memory"])

model, tokenizer = load(str(folder), tokenizer_config={"trust_remote_code": False})
controls = {}
if tokenizer.has_thinking and job["think"] is not None:
    controls["enable_thinking"] = job["think"]
messages = job["messages"]
if tokenizer.has_chat_template:
    # Some templates only accept user/assistant and may drop a system turn.
    # Inspect the actual rendered input before handing it to the model.
    from jinja2.exceptions import TemplateError

    try:
        rendered = tokenizer.apply_chat_template(
            messages, tokenize=False, add_generation_prompt=True, **controls
        )
    except (TemplateError, ValueError):
        if messages[0]["role"] != "system":
            raise
        rendered = ""
    if messages[0]["role"] == "system" and messages[0]["content"].strip() not in rendered:
        combined = messages[0]["content"] + "\n\nUser request\n" + messages[1]["content"]
        rendered = tokenizer.apply_chat_template(
            [{"role": "user", "content": combined}],
            tokenize=False, add_generation_prompt=True, **controls
        )
        if messages[0]["content"].strip() not in rendered:
            sys.exit(8)
    prompt = tokenizer.encode(rendered, add_special_tokens=False)
else:
    prompt = tokenizer.encode("\n\n".join(message["content"] for message in messages))
initial = "normal"
if tokenizer.has_thinking and tokenizer.rfind_think_start(prompt) > tokenizer.rfind_think_end(prompt):
    initial = "reasoning"
state = make_text_state_machine(tokenizer).make_state(tokenizer.response_initial_state or initial)
parts = []
for item in stream_generate(
    model, tokenizer, prompt=prompt, max_tokens=4 if job["probe"] else 8192,
    sampler=make_sampler(temp=job["temperature"]),
):
    if job["probe"]:
        continue
    if item.finish_reason == "length":
        sys.exit(7)
    state, segments = TextStateMachine.split(state, item.text)
    delta = "".join(text for channel, text in segments if channel == "normal")
    parts.append(delta)
    if delta or any(channel == "reasoning" for channel, _ in segments):
        print(json.dumps({"delta": delta, "generated": item.generation_tokens}), flush=True)
content = "".join(parts)
print(json.dumps({"content": "" if job["probe"] else content,
                  "thinking": tokenizer.has_thinking,
                  "tokens": item.prompt_tokens + item.generation_tokens}))
