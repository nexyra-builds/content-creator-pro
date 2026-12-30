# Local animation source and tool contracts

CC-146, CC-148, CC-154, CC-161–169, CC-176 and CC-180 implement the source and
inspection part of Lesson 10. The host uses the Rust libraries directly.
CC-147 owns the Graphics panel. CC-149–153 own isolated execution and engine
adapters. The desktop animation executable remains diagnostic-only.

## Trust and invocation

Use a worker-owned SQLite connection for the portable archive and a separate
one for the local registry. The host opens these stores. Never accept a
connection, path, trusted checksum or grant from tool arguments.

- Pass the editor project, revision, principal, scoped resources and an
  active grant to `cc_154::authorize_animation_call`. The host must hold a
  consistent view of the grant through dispatch. Its `current` callback
  covers revocation, project changes and selection replacement. Use an
  archive scoped to the authorized editor project.
- A request of `None` negotiates definitions. Only implemented tools in
  the grant are included. A call supplies a host request ID, contract version
  0.1.0 and the SHA-256 of the compact serialized argument value. Never trust
  an argument digest supplied by a provider. The broker validates both
  halves of the embedded Draft 2020-12 contract, including error replies.
  Failed registry initialization or an invalid error envelope is a host
  failure and must not be forwarded as a tool result.
- Runtime access requires the pin ID and trusted catalog digest. Project
  access requires an opaque project ID and the authorized revision numbers
  and source digests. Only disclose file text when the request also names
  explicitly authorized file IDs. An omitted inventory revision resolves
  to the latest authorized one. The pinned inventory contract supplies no
  cursor or limit. It returns all file identities for that revision.
- Supply selected clip descriptors and authorized mutation scopes only.
  Bind asset metadata separately from access to asset content. Details
  require an explicit request. File reads use inclusive line numbers.
  Binary responses contain scoped references, never bytes or host paths.
- Creation uses one immediate transaction. A matching retry returns the
  original receipt. A changed payload under the same key fails. The host
  must explicitly grant any subsequent read, including reads of newly
  created files. Saving Python never imports it.

## Runtime packs

The host supplies a catalog digest obtained independently of the downloaded
bytes. The catalog is compact JSON with OS and architecture from Rust's
target constants, exact image byte length, the contract runtime record,
source, recipe, notices, a dependency lock string and a reference inventory.
The lock records font and plugin digest maps and a TeX availability boolean.
Each reference has an ID, kind, title and SHA-256. Text is supplied separately.
Match the record to the machine's qualified capabilities and Performance
settings before publication. An engine name alone grants no accelerator,
execution or isolation capability.

`manage_scene_runtime` reports zero and the total size before invoking the
host's deferred reader. This lets the caller show size and decline. The
reader may be a managed download, an offline file or an existing runtime
image. The host owns transfer deadlines. Partial payloads are transactional.
Rollback rechecks a retained image without opening the reader. Replacing
a pin requires a new ID. No automatic uninstall or Python setup runs.
This library does not ship an engine, a release catalog or a network client.

## Local MCP decision

Do not ship a listening MCP transport in this release. An absent session
is disabled. A host that already authenticated a local peer can use
`cc_161::resolve_local_mcp_call` with a matching peer, grant ID and negotiated
subset. It narrows the grant and invokes the same broker. No model profile
can start a server, authenticate a peer or enable this interface.

See [project state and restore coverage](../../docs/PROJECT_STATE_PERSISTENCE.md)
for storage, migration and desktop integration limits.

## Implementation evidence · 2026-12-28

Linux x86-64, Rust 1.100.1, working tree based on 89dea1cf8bdfbc3850dd5979ed40d26770afac01.
The manual checks invoked the mapped Rust APIs against the local development
libraries. The pack input was the 24,346 bytes of the repository's
`planning/specifications/MANIM_INTEGRATION.md` with synthetic, non-executable
pack metadata, no render backends and no isolation claims. Its SHA-256 was
`693a5441ba52e6a8a96a80707f9fe7fd21525b212f3088f8f7eeff3f227c7f86`.
This checks storage and tool behavior only. It proves nothing about a real
engine distribution, adapter, publisher signature or render output.

| Ticket | Mapped implementation and observations |
| --- | --- |
| [CC-146](../crates/creator-animation/src/cc_146.rs) | Closed and reopened an on-disk scene archive with two Python modules and Noto Sans. Removing the font chunks in a disposable copy returned DEPENDENCY_MISSING. |
| [CC-148](../crates/creator-animation/src/cc_148.rs) | Imported the local sample. A changed byte failed the digest check. Cancelling replacement kept the previous pin active. An uninterrupted replacement added a second pin. |
| [CC-154](../crates/creator-broker/src/cc_154.rs) | Registry initialization compiled all 38 schemas and negotiated six definitions. Missing and wrong-type engine arguments failed. A parent path returned INVALID_INPUT and left one revision. |
| [CC-161](../crates/creator-broker/src/cc_161.rs) | The absent local session was disabled. A narrowed local grant and a denied direct call both returned UNAUTHORIZED. Desktop self-check and offscreen video preview ran without MCP. |
| [CC-162](../crates/creator-broker/src/cc_162.rs) | An empty registry returned no runtimes. The approved pin was visible after import. An unknown pin returned RUNTIME_UNAVAILABLE. |
| [CC-163](../crates/creator-broker/src/cc_163.rs) | The original pin found the local handbook. Reading line 1 returned its header, digest and range. The second pin had no documents and returned NOT_FOUND. |
| [CC-164](../crates/creator-broker/src/cc_164.rs) | At 60 fps, ticks 1080 through 1500 returned the exact half-open range 18–25 seconds. Changing the timeline denied the old request. |
| [CC-165](../crates/creator-broker/src/cc_165.rs) | Inspection returned the pinned source and font inventory without executing an import-time exception. A foreign project was denied. |
| [CC-166](../crates/creator-broker/src/cc_166.rs) | Reading the second line preserved Café and the newline. Combining an authorized module and a sibling file returned only UNAUTHORIZED. |
| [CC-167](../crates/creator-broker/src/cc_167.rs) | The first creation returned revision 1. An identical retry reported replay. A changed name under the same key returned REVISION_CONFLICT. The archive still contained one revision after reopening. |

Commands run from `prod` included

```sh
cargo check --offline --locked -p creator-broker
cargo check --offline --locked -p creator-desktop
cargo build --locked --offline -p creator-animation-api -p creator-broker --message-format json
cargo test --offline --locked -p creator-broker -p creator-animation-api
cargo fmt --check -p creator-animation-api -p creator-broker
cargo +stable clippy --locked --offline -p creator-broker -p creator-animation-api --no-deps --message-format short
cargo build --offline --locked --profile preview -p creator-desktop -p creator-animation
target/preview/creator-desktop --self-check
target/preview/creator-desktop --media-frame "$PWD/docs/media/hd.mp4" | wc -c
```

The HD command emitted 5,184,000 bytes. The same CLI applied to the brand
PNG reported invalid media bounds. No application changes were made for
that separate observation. Cargo discovered zero tests in the two libraries.
The pinned toolchain lacked Clippy, so the matching stable toolchain ran it.
The existing CC-179 argument-count warning is outside this batch.

Remaining qualification includes Windows and Apple silicon, cross-machine
transfer, a real engine pack and external provenance, the complete 19-tool
request matrix, OS isolation and rendered-output recovery. No new regression
tests or test cases were added. No human UAT or measured speedup is claimed.
Portable name handling follows [Windows file naming](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file)
and [Apple filesystem normalization](https://developer.apple.com/library/archive/documentation/FileManagement/Conceptual/APFS_Guide/FAQ/FAQ.html).

## Local register changes and performance

| Ticket | Code complete | Partial | Remaining | Human UAT | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| CC-146 | 36 → 37 | 53 → 53 | 204 → 203 | 0 → 0 | 293 |
| CC-148 | 37 → 38 | 53 → 53 | 203 → 202 | 0 → 0 | 293 |
| CC-154 | 38 → 39 | 53 → 53 | 202 → 201 | 0 → 0 | 293 |
| CC-161 | 39 → 40 | 53 → 53 | 201 → 200 | 0 → 0 | 293 |
| CC-162 | 40 → 41 | 53 → 53 | 200 → 199 | 0 → 0 | 293 |
| CC-163 | 41 → 42 | 53 → 53 | 199 → 198 | 0 → 0 | 293 |
| CC-164 | 42 → 43 | 53 → 53 | 198 → 197 | 0 → 0 | 293 |
| CC-165 | 43 → 44 | 53 → 53 | 197 → 196 | 0 → 0 | 293 |
| CC-166 | 44 → 45 | 53 → 53 | 196 → 195 | 0 → 0 | 293 |
| CC-167 | 45 → 46 | 53 → 53 | 195 → 194 | 0 → 0 | 293 |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-146 · Archive revision | Pending handler | Not benchmarked | No comparison |
| CC-148 · Manage runtime | Pending handler | Not benchmarked | No comparison |
| CC-154 · Authorize and dispatch | Pending handler | Not benchmarked | No comparison |
| CC-161 · Local adapter | Pending handler | Not benchmarked | No comparison |
| CC-162 · Runtime inventory | Pending handler | Not benchmarked | No comparison |
| CC-163 · Reference lookup | Pending handler | Not benchmarked | No comparison |
| CC-164 · Read selection | Pending handler | Not benchmarked | No comparison |
| CC-165 · Inspect source | Pending handler | Not benchmarked | No comparison |
| CC-166 · Read files | Pending handler | Not benchmarked | No comparison |
| CC-167 · Create project | Pending handler | Not benchmarked | No comparison |

## Editing, static discovery and dependency review · 2026-12-28

The desktop Graphics panel and rendering workers are separate work. The
broker now exposes ten tools, subject to the host grant. The
[local 0.1.0 transcript](animation-broker-0.1.0.json) contains the manual
requests and validated responses, including denials. It uses the synthetic
offline catalog described above, Noto Sans and two local example modules.
The local host used in-memory SQLite stores, the same Linux development
profile and the public Rust dispatch entry point. It granted revision 1,
then granted revision 2 and its files in separate steps. All requests went
through the embedded input and output schemas. No desktop user data,
credentials, provider calls or executable runtime pack were used.

- [CC-168](../crates/creator-broker/src/cc_168.rs) stages all four file
  operations using the original IDs and hashes. Writes stay inside the
  archive, so logical paths cannot follow symlinks. The final namespace
  passes the CC-146 portable-name checks. Source hashes stream once per
  distinct content and size. A bad hash on the final rename returned
  `REVISION_CONFLICT`. Reading both files returned the unchanged 44 and
  16 bytes, including the original UTF-8 text and newline. Correcting the
  hash committed revision 2 and a retry returned that same revision.
- [CC-169](../crates/creator-broker/src/cc_169.rs) parses one authorized
  module at a time with Tree-sitter. It follows named imports, aliases and
  class relationships without evaluating Python. Registered scene references
  are revision-bound. The first request lacked file grants and returned
  `UNAUTHORIZED`. With grants it found Arrow, reported the factory at line 5,
  column 1 and returned incomplete discovery with no execution. The module's
  top-level exception did not run. Syntax locations use one-based lines and
  UTF-8 byte columns. A static candidate still requires isolated validation.
- [CC-180](../crates/creator-broker/src/cc_180.rs) checks both revisions
  and reuses the atomic writer. Restoring revision 1 at head 2 twice
  returned revision 3 twice. A fresh stale request failed. The archive
  contained exactly revisions 1, 2 and 3. This source-only path has no
  timeline or output writer. No live timeline or rendered artifact was
  available for a byte comparison.
- [CC-176](../crates/creator-broker/src/cc_176.rs) records a local review
  proposal. An unknown package returned `requires_resolution`, no new lock,
  and `installed_anything=false`. A URL in place of a package name returned
  `INVALID_INPUT`. The default pin remained `offline`. Linux
  `strace -f -qq -e trace=network,execve` recorded only the initial host
  executable launch across the transcript.

### App-managed dependencies

The host supplies an independently trusted pack manifest to CC-148. Its
optional `dependency_catalog` and the lock's optional `dependencies` are
objects keyed by ecosystem and normalized name, such as
`python_package:example-module`. Each value gives an exact `version`,
a publisher or catalog `source` ID and `artifact_sha256`. Unknown requests
and unsupported constraints require resolution. Only approved pack metadata
can provide provenance. The response schema exposes hashes and the host
review record retains source IDs and the exact proposed lock.

A proposal never opens a package, calls an installer or switches the active
runtime. Only the local host may pass a reviewed `approved_dependency_proposal`
and authorize a matching, independently trusted pack to CC-148. A change
requires a fresh pin, matching engine, lock bytes and lock digest. The manager
checks the complete pack image before committing. Earlier pins stay available.
A live publisher pack and host approval workflow still require qualification.

### Verification and register

Ran the existing Cargo build for both libraries, formatting checks, stable
Clippy, library and doc-test discovery and the desktop Cargo check with the
commands above. The two libraries still contain zero automated tests.
Clippy reported the existing CC-179 argument-count warning. No installer,
GPU workload, native Windows or Apple silicon execution, human UAT or
comparable performance benchmark was involved.

| Ticket | Code complete | Partial | Remaining | Human UAT | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| CC-168 | 46 → 47 | 53 → 53 | 194 → 193 | 0 → 0 | 293 |
| CC-169 | 47 → 48 | 53 → 53 | 193 → 192 | 0 → 0 | 293 |
| CC-180 | 48 → 49 | 53 → 53 | 192 → 191 | 0 → 0 | 293 |
| CC-176 | 49 → 50 | 53 → 53 | 191 → 190 | 0 → 0 | 293 |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-168 · Atomic source editing | Pending handler | Not benchmarked | No comparison |
| CC-169 · Static discovery | Pending handler | Not benchmarked | No comparison |
| CC-180 · Restore source | Pending handler | Not benchmarked | No comparison |
| CC-176 · Dependency proposal | Pending handler | Not benchmarked | No comparison |

## Desktop authoring and OpenAI · 2026-12-29

Open **Animation studio** and select **ChatGPT** for a description or
**Manual** to paste Python for ManimGL 1.7.2 or Manim Community 0.22.1.
Check the selected engine after pasting. Manual works with OpenAI off.
Pasting Python into Manual or ChatGPT → Advanced saves the active script locally.
Choose **Script library** beside **Manual** to edit the title and use case.
Select **Save to library** to store changes, or **Open** to reuse a script in
Manual without running it. Avoid pasting secrets. Chat prompts and other files
in a multi-file scene stay out of the library.

Changing the script clears its old preview, playhead and deployment controls.
Retrying the same source keeps its verified preview visible while the new
movie renders. Existing timeline clips stay intact.

**Render preview** checks an uninspected script locally. If several scenes
are present, select one and click **Render preview** again. Both tabs use
the editor viewer. Drag the picture or a corner, then choose the destination
and confirm placement. You can also start with a blank scene or title,
or import individual UTF-8 Python files or a folder. Folder import keeps relative names in **My graphics**, skips hidden
entries and non-Python files and rejects symbolic links and Windows reparse
points. The scan stops at 16,384 entries. The working tree accepts 1,024
Python files totaling up to 8 MiB. Review all files before saving.

**Render preview** discovers top-level scenes automatically.
For a single render the Linux renderer estimates total frames with a timing pass inside its
sandbox. Scene construction may run twice. The counter reports rendered
frames and estimates the remaining drawing time. Final movie checks can
take additional time. Find phase changes and categorized failures in
**Settings → Logs**.

For ManimGL, a single-file scene can be divided into chapters when
`construct` calls distinct, parameterless scene methods in order. Each
chapter reconstructs the preceding state using the engine's skip mode.
Dynamic scripts, unsupported structures, fractional rates and range conversion
use one render. The worker count uses the CPU and memory budget in
**Settings → Performance**. CPU mode skips the optional NVIDIA probe.
On Linux, automatic selection checks NVIDIA load, available device memory
and an isolated OpenGL draw and readback. The studio displays the active
backend and worker count. Parallel jobs skip the duration prepass and
show reported frames, verified sections and an approximate time remaining
based on section completion. Chapters can have very different costs.

A new standalone preview can play the first verified chapter while the rest render.
Playback waits at gaps. The full movie becomes available for scrubbing
and deployment after final verification. Repeating a compatible render
can reuse verified chapter bytes while the project stays open. Changing
an earlier chapter invalidates dependent chapters.

**Deploy to timeline** pauses playback and replaces the picture with a progress
view. Check the layer, resolution and frame rate at the top. A draft goes through
**Prepare**, **Render**, **Verify** and **Place**. A verified movie that already
matches the project goes straight to **Place**. The time estimate covers the
current render or copy. A moving bar shows activity when a phase has no known
total. **Stop** during rendering returns to the verified preview. The final
timeline write closes the studio on success. If deployment fails, the preview
returns with a reason above it.

Static inspection runs on a blocking worker with cancellation and never imports Python. It handles common scene bases, aliases, decorated
classes and local inheritance. Dynamic factories and cross-file inheritance
can require runtime discovery. Syntax diagnostics are advisory.

**Save scene revision** commits all open Python files and the current
scene choice. **Use & save** does the same after replacing the open file
with the reviewed proposal. **Discard** leaves the working file intact.
Reopen a saved project or undo a source revision to recover committed
source. **Restore previous draft** is session-local. Use **File → Save**
to publish the project packet. The [persistence inventory](../../docs/PROJECT_STATE_PERSISTENCE.md)
describes the limits of source-only revisions.

**Settings → AI** offers access to the model list and a connection
check. Testing with a new key saves it in the operating system credential
store only after model access succeeds. API charges are separate from
ChatGPT. Discovery and connection checks do not send scene text or generate
a response. Model access alone does not establish a positive credit balance,
tool access or streaming support. The model, credential reference, local budget
and average rate are [device settings](../../docs/PROJECT_STATE_PERSISTENCE.md).
The session meter estimates cost. The **API billing** link opens the provider's
billing page for checking the paying organization. A local budget cannot fund
requests or change provider limits. See the [verification report](RUNTIME_PORTABILITY_2026-12-29.md).

In Animation studio, **Create & preview** sends the description and asks for
one animation. The editor inspects the complete reply, saves the scene and
requests an isolated local render. **Update & preview** discloses that it sends
the generated source and any current scene diagnostic with the change request.
The editor checks the source against this session's generation or the file explicitly selected with **Use current animation**. Selecting a
different file, editing manually or reopening a project clears this association.
Only explicit placement changes the timeline. The app never retries a billed
request on its own.

In **Advanced** the user may copy timed words from
the highlighted audio into that visible prompt before sending. The current
file or proposal (including the selected class when present) and the
highlighted range with output settings require separate, single-use opt-ins.
**Add diagnostic to Describe** stages an inspection message in the editable
prompt. To request another revision before saving, check **Include proposed
code** and choose **Ask OpenAI to revise**. Each retry needs another user
action. A failed request leaves the current proposal available. The only tool exposed to OpenAI is the authorized
`manim_read_selection` contract. It has no asset, file or edit grants.
Image review is disabled. Closing the panel or changing the selection or
project cancels pending work. Stop cannot retract an already sent request.

CC-158 accepts the direct OpenAI HTTPS endpoint only. The transport disables
redirects, environment proxies and response storage requests. It binds streamed
call IDs to completed arguments, validates a tool request and result through
CC-154, and returns the corresponding function output in a stateless continuation.
The final generation turn requests a complete JSON response. Only a completed
assistant answer can reach inspection. Commentary is excluded. Transport errors,
provider error bodies and keys are never displayed verbatim. Token totals
are shown only when the provider supplies usage for all turns.

The broker also accepts scoped `manim_validate_scene` requests for existing
archived projects. CC-171 checks current revision and module grants before
replaying a matching syntax receipt. It reuses CC-169 for the whole snapshot.
Runtime validation requires a host-qualified isolated session. The desktop
uses the local Rust adapter for user-initiated rendering, independent of
the diagnostic executable. See the [desktop rendering report](MANIM_AUTHORING_2026-12-29.md)
for Linux prerequisites, native platform limits, verification and placement.
The OpenAI grant does not include execution or timeline mutation.

The implementation follows the [OpenAI function calling contract](https://developers.openai.com/api/docs/guides/function-calling),
[model listing](https://developers.openai.com/api/reference/resources/models/methods/list/)
and [streaming events](https://developers.openai.com/api/docs/guides/streaming-responses).
Credential backends use [Apple Keychain](https://developer.apple.com/documentation/security/keychain-services),
[Windows credentials](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew)
and [Secret Service](https://specifications.freedesktop.org/secret-service/latest/)
through [keyring](https://docs.rs/keyring/3.6.3/keyring/).

## Local generation and broker execution · 2026-12-30

**CC-159** adds Ollama under Settings → AI. Use a trusted loopback server,
load the installed models, pick a local chat model and test it. The client
checks the selected model before sending source and refuses advertised
remote aliases. It uses [native chat](https://docs.ollama.com/api/chat)
without OpenAI credentials. An endpoint can misreport where inference runs.
For offline operation disable cloud access on the server as described in
the [Ollama FAQ](https://docs.ollama.com/faq). Conversation context stays
in the session. The range tool still requires opt-in. Neither provider
receives a worker session or permission to modify the timeline.

**Local model selection.** Open Animation Studio with Ctrl+Shift+G and
choose **Ollama**. Select a model and click **Download from Hugging Face**
if needed. A check mark identifies installed models. Describe the scene
and click **Generate ManimGL & preview**. Use **Refresh** if you installed
a model outside the editor. **AI settings** opens the same selection with
thinking, accuracy and connection controls. GGUF uses a
running local Ollama service if available. If the default loopback address
refuses the connection, packaged builds verify the bundled CLI against
the runtime manifest and start it with cloud disabled. Development trees
can use an installed CLI. Custom ports stay under user control. CPU mode
requests zero GPU layers.
The open-source MLX LM worker on Apple Silicon uses pinned MLX conversions,
including the 8-bit Jackrong 4B checkpoint without a promise of MTP decoding.
It receives text on stdin and runs generation offline. It has no timeline tools.

**Thinking mode** defaults to Auto. Precise requests thinking on supported
models, with Ollama preserving room for code on short windows and continuation
turns. Explicit On or Off overrides Auto where supported. Precise uses zero
temperature for Coder models and 0.1 otherwise. Balanced uses 0.4 and Creative
uses 0.8.

In either AI settings tab, expand **System Prompt for Manim** to read or
copy the instructions. CC-158 and CC-159 use the same embedded Markdown
on the first animation request and each revision. OpenAI uses the Responses
instructions field. Ollama starts the message list with the system turn and
retains it during tool calls and continuations. MLX checks the rendered text
and includes the instructions with the user request if a template discards
the system role. No server-wide model configuration changes. Connection
checks and downloads do not receive the animation brief.

CC-147 shows a bounded, highlighted view of incoming local code. Time to
first token includes model loading. Speed and time to the current segment
limit use generated token counts where available. The approximation mark
indicates a fallback estimate. A model may stop early or require another
turn. Only the assembled result goes to source inspection.

Ollama uses 92% of the smaller of the model context and the memory-based
window. The request disables shifting and truncation and estimates an
earlier handoff using input size and reported prompt usage. On a length
stop the app keeps complete Python lines and asks for the next lines using
the original brief, selected range facts, a method outline and recent code.
Prior revision source is included again if it fits. Stop retires the job.
A missing result, nonadvancing turn, exhausted context, 64-turn ceiling,
one-hour deadline or 1 MiB source limit can end the job without replacing
the working source. ChatGPT and MLX keep their own single-generation limits.

**Host integration.** CC-154 dispatches all 19 contracts. Executable calls
require the host to supply a shared `cc_172::Session`, a positive parallel
job allowance and profiles keyed by authorized resource budget ID. A profile
binds a runtime pin, trusted pack manifest digest, installation directory,
isolation identity, backend, CPU and memory budgets, deadline and optional
device. Bind the session to the host grant. The host must refresh revision,
file, asset and selection grants as work changes. A default session cannot
launch a worker. The existing CC-149–153 adapters own OS containment.

- CC-170 and CC-171 use the same isolated resolver for dynamic scene
  discovery and validation. Poll successful discovery before using its
  scene IDs. The locator is archived at that point. Syntax remains local
  and does not require a worker. Runtime checks execute a dry scene pass.
- CC-172–175 keep jobs and their private media alive for the session.
  Use a qualified straight-alpha BT.709 QTRLE MOV profile or an RGBA
  sequence profile advertising `decode_verified_rgba`. Poll the job to
  completion, including after a cancellation request. Only a verified
  output and matching verification ID permit preview or placement.
  A PNG reference requires the consumer's vision capability and explicit
  permission. The host retrieves the PNG under the same principal and grant.
- CC-177 writes typed controls into the source archive. Reauthorize the
  new revision and its files, resolve its scenes and validate their values.
- CC-178 and CC-179 transact against the broker archive. On first use supply
  the complete timeline with `timeline_id`, decimal string `revision` and a
  `clips` array. Clip descriptors include `id`, decimal string `revision`,
  `track_id`, inclusive `start` and exclusive `end` in 48 kHz ticks. The
  current selection separately restricts permitted tracks and intervals.
  Archive edits record before and after states with verified media. The
  desktop editor continues to use its own placement and undo path.
  See [persistence coverage](../../docs/PROJECT_STATE_PERSISTENCE.md).

### Implementation register and verification

Each row below shows the contribution to the local planner totals. The
mapped Rust sources live in [creator-broker](../crates/creator-broker/src/).
No remote Jira change or human acceptance is recorded.

| Ticket and operation | Code complete | Partial | Remaining | Human UAT | Total |
| --- | --- | --- | --- | --- | --- |
| CC-159 · Local chat | 54 → 55 | 63 → 63 | 176 → 175 | 0 → 0 | 293 |
| CC-170 · Discovery | 55 → 56 | 63 → 63 | 175 → 174 | 0 → 0 | 293 |
| CC-171 · Validation | 56 → 57 | 63 → 62 | 174 → 174 | 0 → 0 | 293 |
| CC-172 · Render | 57 → 58 | 62 → 62 | 174 → 173 | 0 → 0 | 293 |
| CC-173 · Status | 58 → 59 | 62 → 62 | 173 → 172 | 0 → 0 | 293 |
| CC-174 · Cancel | 59 → 60 | 62 → 62 | 172 → 171 | 0 → 0 | 293 |
| CC-175 · Preview | 60 → 61 | 62 → 62 | 171 → 170 | 0 → 0 | 293 |
| CC-177 · Bind controls | 61 → 62 | 62 → 62 | 170 → 169 | 0 → 0 | 293 |
| CC-178 · Insert | 62 → 63 | 62 → 62 | 169 → 168 | 0 → 0 | 293 |
| CC-179 · Update | 63 → 64 | 62 → 62 | 168 → 167 | 0 → 0 | 293 |

Checks from `prod/` on the Linux development host used the preview profile.

```sh
cargo check --locked --offline --profile preview -p creator-desktop
cargo +stable check --locked --offline --profile preview -p creator-desktop --target aarch64-apple-darwin --target x86_64-pc-windows-gnu
cargo test --locked --offline --profile preview -p creator-broker -p creator-animation-api --lib
```

All three target checks passed. Cross-checks used the local cross-compiler
wrappers and macOS deployment target 14.0. Neither cross target ran natively.
Both library harnesses reported zero tests. The embedded resolver compiled
with both bundled Linux interpreters. Schema inspection covered all 38
input and output schemas and the 12 existing transcript pairs. Those pairs
exercise earlier operations. No new test cases were written. Live Ollama
and Qwen, the new tools' success and denial scenarios, native sandbox
execution, media verification and timeline rollback still need functional
qualification. No benchmark was run for any of the ten operations.

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-159 · Local chat | Unmeasured | Unmeasured | Unknown |
| CC-170 · Discovery | Unmeasured | Unmeasured | Unknown |
| CC-171 · Validation | Unmeasured | Unmeasured | Unknown |
| CC-172 · Render | Unmeasured | Unmeasured | Unknown |
| CC-173 · Status | Unmeasured | Unmeasured | Unknown |
| CC-174 · Cancel | Unmeasured | Unmeasured | Unknown |
| CC-175 · Preview | Unmeasured | Unmeasured | Unknown |
| CC-177 · Bind controls | Unmeasured | Unmeasured | Unknown |
| CC-178 · Insert | Unmeasured | Unmeasured | Unknown |
| CC-179 · Update | Unmeasured | Unmeasured | Unknown |

### Local model dropdown and prompt review · 2026-12-30

CC-157 covers local request authorization in `cc_157.rs`. CC-158 exposes
the shared OpenAI prompt in `cc_158.rs`. CC-159 handles local inference in
`cc_159.rs` and `cc_159_mlx.py`. The desktop controls live in
`apps/creator-desktop/src/ui/settings.rs` and `main.rs`.

The register was unchanged before and after each of these enhancements.

| Status | Previous | Current | Change |
| --- | ---: | ---: | ---: |
| **Code completed to JIRA spec/req.** | **64** | **64** | **0** |
| Partially implemented | 62 | 62 | 0 |
| Remaining | 167 | 167 | 0 |
| Human UAT completed | 0 | 0 | 0 |
| **Total** | **293** | **293** | **0** |

| Operation | Original | Updated | Time reduction |
| --- | --- | --- | --- |
| CC-157 model selection and downloads | Unmeasured | Unmeasured | Unknown |
| CC-158 prompt display and copy | Unmeasured | Unmeasured | Unknown |
| CC-159 local generation | Unmeasured | Unmeasured | Unknown |

Locked preview Cargo checks passed on Linux and cross-target checks passed
for Windows x64 GNU and Apple Silicon. The Mac dependency dry run resolved
92 packages including the existing ManimGL dependencies. Local Ollama
0.40.26 reported cloud disabled and detected the NVIDIA RTX A3000 Laptop
GPU. No model weights were installed. Model transfers, generation, the
clipboard interaction and native Windows and Mac execution remain unverified.


### Shared prompt and local streaming qualification · 2026-12-30

The status and unmeasured performance tables above also apply to this
update. CC-11 adds Ollama archive and license pins in
`tools/ci/media-lock.json` and native staging in `tools/ci/stage_runtime.py`.
The preview workflow installs zstd on Ubuntu. CI packages the pinned
inference binaries without executing them, downloading model weights or
sending generation requests. No runtime or model files are committed. CC-147 displays ephemeral generation progress in `ui.rs`
and `main.rs`. CC-158 and CC-159 share the full prompt reviewed in Settings.
The Markdown matched the supplied attachment exactly.

The Linux desktop check and Windows x64 GNU and Apple Silicon cross-target
checks used the locked preview commands above. The broker library harness
reported zero tests. Python compilation checked the MLX helper and staging
script. The local actionlint version required an exception for the Ubuntu
26.04 runner label. No installer build, native Windows or Mac run, live
model generation, continuation timing or clipboard UAT was performed.
