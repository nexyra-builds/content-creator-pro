# Requirements and current decisions

These files preserve the full Content Creator Pro by Nexyra specification. A requirement's presence here does not mean the feature has been implemented. Consult [the full audit](FEATURE_GAP_AUDIT.md) and [the 56-record gap register](FEATURE_GAP_MATRIX.csv) for current source status and original acceptance criteria.

## Requirement hierarchy

1. The latest explicit user decisions below take precedence over earlier mockup labels or conflicting interaction details.
2. PRODUCT_SPEC.md, DESIGN_SPEC.md and AUTOMATION_MATRIX.csv retain the full product, native-UI, performance and acceptance requirements.
3. MANIM_INTEGRATION.md and MANIM_TOOLS.json retain the complete animation authoring/runtime/provider/tool requirements.
4. FEATURE_GAP_AUDIT.md, FEATURE_GAP_MATRIX.csv and FEATURE_STATUS.md describe current implementation status. They do not reduce required scope.

## Latest decisions — 9 December 2026

- Product name: **Content Creator Pro by Nexyra**. Earlier Content Cut Pro / Open Demo Studio names are superseded.
- A free, open source screen recorder and editor for macOS, Linux and Windows. No paid quality tiers, watermark, trial, credits or artificial project/recording-duration quotas.
- Keep the supplied reference layout and navy visual language. The current default workspace includes the established preview, asset area, default inspector and timeline.
- Clicking the timeline opens a chooser; advanced controls use the existing inspector as nested panels. Back/Close/Escape preserve selection and committed changes. This supersedes any earlier requirement for a permanently visible six-action strip; the same actions remain required through the chooser.
- **When no video is loaded, show the Nexyra logo in the viewer. File → New Video returns to that empty state. Do not show the girl illustration, sample footage, decorative fake clips or a pretend camera frame.** Brand UI is not project media and must never be included as an export watermark or automatically inserted clip.
- Preserve unsaved work through the existing save/discard/cancel flow. Cancelling New Video or a file dialog must not reset the project. Failed imports must leave the current state intact.
- Optional webcam is off by default and is enabled during recording only when the user chooses it. The finished design must retain independent editable synchronized camera and screen sources as well as an optional composed take.
- The native Rust UI/no-web-shell criterion remains required. The current Tauri webview does not satisfy it; the earlier Iced mention was a candidate pending qualification.
- Optional CPU/NVIDIA/Apple/MLX paths remain separate capabilities; no model or cloud account is mandatory for ordinary recording and editing.
- Complete Manim source authoring remains available without a model. Optional OpenAI API, Ollama/Qwen and vLLM assistance should use the same implemented broker and tools.
- All seven mandatory capability groups and the broader professional/Final Cut-derived workflows remain required. Delivery order is not a removal of scope.

## Provenance

The five retained specification files were copied from the existing Content Creator Pro deliverables, including design revision 5, all 56 automation records and all 19 Manim tool contracts. Their original IDs, acceptance criteria and historical design prose are retained. This file records subsequent decisions so old sample-preview wording cannot override the new empty-state instruction.
