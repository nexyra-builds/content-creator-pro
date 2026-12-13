# Native architecture and implementation order

CC-02, CC-04, CC-08, CC-38 · Development baseline 0.3.0

## What is connected today

The workspace contains 33 Cargo packages. Nineteen libraries hold the 279 Jira-specific entry points. Six support libraries supply shared value types, worker contracts, process-based media inspection, hardware discovery, streams and optional device bindings. One desktop app, five worker binaries and two Rust developer tools complete the workspace. All application and tooling source written for this project is Rust. Cargo metadata, static artwork, documentation, reference media and traceability data are separate.

| Boundary | Current responsibility | Integration limit |
|---|---|---|
| [Desktop](../apps/creator-desktop/src/main.rs) | Own the window state, subscription clock, menus, modal intent, file jobs and inspector stack. | One foreground file operation at a time. No playback clock. |
| [Launch layer](../apps/creator-desktop/src/launch.rs) | Rasterize the static wordmark once per display size and draw the elapsed-time bar. | Temporary display state. No media tracks or worker messages. |
| [Session](../apps/creator-desktop/src/session.rs) | Stage imports, write a temporary media list, flush it and replace the destination. | A list is a separate development format. Project v2 and recovery remain open. |
| [Probe](../crates/creator-probe/src/lib.rs) → [render worker](../workers/creator-render/src/headers.rs) | Start the sibling executable for each authorized inspection, read a bounded versioned reply and stop an unresponsive process. | Single file and metadata only. No shared video transport. |
| [Performance](../apps/creator-desktop/src/performance.rs) | Schedule selection changes, read live summaries, persist budgets and report processing mode. | One analysis per editor. Other media stages still need integration. |
| [Resources](../crates/creator-resources/src/lib.rs) and [admission](../crates/creator-media/src/cc_045.rs) | Size requests per host and check concurrent demand. | Estimated memory, no global OS CPU or memory enforcement. |
| [Analysis](../workers/creator-analysis/src/main.rs) and [streams](../crates/creator-streams/src/lib.rs) | Read from local FFmpeg pipes, measure luma change and audio peaks, report bounded progress and cache the result. | Sampling only. No delivery frame transport. |
| [Core clocks](../crates/creator-core/src/time.rs) | Represent signed ticks, rational time bases, half-open spans and presentation timestamps. | Compiled library. The desktop displays container milliseconds. |
| [Worker contracts](../crates/creator-ipc/src/lib.rs) | Describe project and job identity, bounded queues, deadlines, cancellation, recorder transitions and render values. | Queue operations are local to a process. Analysis has its own bounded process protocol. General-purpose durable supervision remains open. |
| [Ticket contracts](../crates/creator-contracts/src/lib.rs) | Give every task an explicit context, return type and failure path. | Domain types are provisional. A pending return has no media side effect. |
| [Planner](../tools/creator-plan/src/main.rs) and [packager](../tools/creator-pack/src/main.rs) | Generate local engineering records and stage a Linux development DEB. | No remote Jira writes, publishing or production signing. |

The UI calls concrete metadata and analysis services. The worker uses the CC-45 and CC-134 admission logic, the CC-133 device policy and CC-142 luma functions. See [Performance](PERFORMANCE.md) for the exact scope. A contributor should extract the proven behavior into the relevant contract when its connected path is ready. Keep the dependencies directed from the app toward services and shared value types. The media core must remain independent of Iced and platform SDKs.

## Launch sequencing

1. During the first 2.250 seconds the editor accepts window lifecycle events, including close. Center the transparent [on-dark SVG](../assets/brand/concept-04/original-header-on-dark.svg) over navy. Its canvas uses 60% of the window width. A white line three physical pixels high grows between the same 20% gutters near the bottom. It represents elapsed time.
2. At the first tick reaching 2,250 ms, release the launch layer and its cached logo. The same frame shows either the full-window Performance page or the editor. The startup timer has no fade or mosaic phase.
3. A missing setup acknowledgement opens Performance. Apply or Skip stores the choice in the per-user settings. The File menu can reopen Performance later. The wide header, File menu and empty viewer share a handle to the same SVG. A new project does not repeat startup. The native window, header icon and Linux launcher use the Revision 7 clapperboard SVG.
4. Before layout, the desktop installs the embedded Montserrat Medium 7.200 face at weight 500 as the only face in the shared UI font catalog. Both renderers and the timeline use that face. The artwork stays outside the project and timeline. Future delivery paths still require CC-07.

### CC-47 and CC-49 · Display scale

The workspace pins the software renderer to the included [iced_tiny_skia 0.13.0](../vendor/iced_tiny_skia/Cargo.toml) under its [MIT license](../vendor/iced_tiny_skia/LICENSE). The registry source checksum before local edits was `c625d368284fcc43b0b36b176f76eff1abebe7959dd58bd8ce6897d641962a50`. The SVG pipeline receives physical bounds only once. Text, canvas geometry and clipping apply local transforms before display scale. Partial redraws intersect canvas damage in local space before translating it. Both the default CPU renderer and the optional software fallback use this patch.

## How to take a function from scaffold to application

Every contract is named in [entrypoints.tsv](../planning/entrypoints.tsv). Start with its ticket, read the prerequisites, follow the required implementation items and preserve the original failure semantics. Functions return `Result<T, Failure>`. An unimplemented call returns `Failure::Pending` with the Jira key. A cancelled context returns `Failure::Cancelled`. Keep unsupported services unavailable in the UI. An empty success value would hide missing behavior.

For CC-91, start from a source-space pointer sample and its hotspot. Use CC-90 to recover the trajectory. Map the time through CC-28. Apply the CC-91 scale curve around the hotspot before the camera transform. The default motion runs from 1× to 1.65× and back to 1× over 0.6 output seconds. Preserve separate options for glow, sound and zoom. Use CC-39 to compile the effect once for preview and delivery. Let CC-125 commit a reviewed automation as one reversible command. This is the intended connection sequence. The current viewer cannot display this effect.

| Owner crates under `crates/` | Work to implement next |
|---|---|
| `creator-platform`, `creator-release`, `creator-quality` | Complete supervised worker startup, typed errors, manifest integrity, required installers and the evidence ledger. Keep release approval independent of the drawing code. |
| `creator-core`, `creator-storage` | Connect exact clocks to source identities, retiming and anchor relationships. Persist project v2, edits, jobs, snapshots, relinking and portable bundles. |
| `creator-media`, `creator-timeline` | Resolve a selected interval to a project revision. Decode sources into bounded frame and sound buffers. Compile one immutable scene for CPU preview and export. Add proxy, transport and edit commands. |
| `creator-ui`, `creator-graphics` | Bind scoped actions to commands. Implement direct manipulation, pointer pulse, zoom and pan, annotations, title animation and responsive inspector motion. |
| `creator-capture` | Acquire consented screen, optional camera and independent audio. Use X11 or Wayland portal and PipeWire on Linux, Windows Graphics Capture and WASAPI on Windows, ScreenCaptureKit and AVFoundation on Mac. Preserve clean originals, live optional inset and recovery state. |
| `creator-speech`, `creator-audio`, `creator-automation` | Keep local recognition optional. Retain word times through edits, export transcripts and subtitles, propose conservative cleanup, mix music and effects and expose reversible one-click recipes. |
| `creator-compute` | Guarantee a complete CPU path first. Probe per stage, preserve the user's choice and recover from accelerator failure without partial publication. |
| `creator-animation`, `creator-broker` | Validate the 19 Manim contracts, pin the runtime, enforce grants and isolate execution. Never let a provider invoke a host shell. |
| `creator-studio`, `creator-interchange`, `creator-delivery` | Add professional workflows, interchange with loss reports, format-specific delivery, caption and transcript sidecars, recoverable batches and atomic publishing. |

The library packages in the capture and animation directories use the `-api` suffix to avoid colliding with the corresponding worker executable names. Rust signatures are the implementation starting point. Do not serialize a domain struct as an unversioned file or network protocol.

## Compute and language decisions

The default interface renders on the CPU. Iced's optional `gpu-ui` feature concerns drawing the interface only. It has not been qualified. The [device adapter](ACCELERATORS.md) is scoped to sampled luma differences. Other processing stages and hardware acceptance for CC-131–CC-145 remain open. A CPU-rendered UI does not establish software video delivery.

| Targets | Planned optional acceleration | Required fallback |
|---|---|---|
| Linux and Windows x64 | Probe NVIDIA NVDEC, NVENC and CUDA analysis independently for the requested codec, profile and workload. | Local CPU decoding, rendering, inference and export. |
| Apple silicon including M1 | Probe VideoToolbox, Metal and an optional arm64 MLX worker separately. MLX is scoped to eligible scene scoring and speech work. | Native local CPU operation with no MLX installation. |
| Intel Mac | Qualify eligible VideoToolbox devices separately. Keep arm64 MLX out of the bundle. | Local CPU operation. |

The active analysis worker can use optional native libraries for scene scoring. The separate capture, animation and standalone MLX executables are placeholders. The ManimGL and speech requirements are retained verbatim as planning inputs. No Python, JavaScript, shell source or embedded HTML application ships in this workspace. Where a historical ticket calls for a non-Rust script, keep its outcome and record the replacement in Rust. ManimGL itself normally runs Python. A real integration requires an explicit external runtime boundary or a revised runtime decision. No such runtime, cloud call, model key or arbitrary code execution is included here.

## Required packages and gates

| Target | Build tickets | Native acceptance | Current state |
|---|---|---|---|
| Linux x64 | CC-12–CC-15 | CC-230 | Unsigned development DEB only. RPM and AppImage pending. |
| Windows x64 MSVC | CC-16–CC-18 | CC-231 | Signing, EXE and MSI pending. |
| macOS arm64 | CC-19–CC-21, CC-24 | CC-232 | Bundle signing, DMG, PKG and notarization pending. |
| macOS x64 | CC-19, CC-22–CC-24 | CC-233 | Bundle signing, DMG, PKG and notarization pending. |

Follow [checkpoints A through F](../planning/trace/first-changes-and-checkpoints.json) and the [release inventory](../planning/trace/release-artifacts.json). First finish the installed shell on every native target. Then prove one reversible edit across restart and export, a synchronized live take, narrated automation and professional workflows. CC-234 and CC-279 require the same reviewed build and all nine signed artifacts with installed evidence. No checkpoint is complete in this handoff.
