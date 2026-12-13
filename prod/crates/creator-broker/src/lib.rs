//! CC-154, CC-157, CC-158, CC-159, CC-160, CC-161, CC-162, CC-163, CC-164, CC-165, CC-166, CC-167, CC-168, CC-169, CC-170, CC-171, CC-172, CC-173, CC-174, CC-175, CC-176, CC-177, CC-178, CC-179, CC-180
//! Typed broker operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-154 · Implement the provider-neutral Manim dispatch boundary
pub mod cc_154;
/// CC-157 · Implement connection profiles and explicit context sharing
pub mod cc_157;
/// CC-158 · Connect the OpenAI API to the local animation broker
pub mod cc_158;
/// CC-159 · Connect Ollama and an installed Qwen model
pub mod cc_159;
/// CC-160 · Connect a self-hosted vLLM endpoint
pub mod cc_160;
/// CC-161 · Define the optional local MCP adapter boundary
pub mod cc_161;
/// CC-162 · manim_get_runtime — Inspect Manim runtimes
pub mod cc_162;
/// CC-163 · manim_search_reference — Search or read pinned reference material
pub mod cc_163;
/// CC-164 · manim_read_selection — Read authorized editor context
pub mod cc_164;
/// CC-165 · manim_inspect_project — Inspect an animation project
pub mod cc_165;
/// CC-166 · manim_read_files — Read authorized project files
pub mod cc_166;
/// CC-167 · manim_create_project — Create an authored Manim project
pub mod cc_167;
/// CC-168 · manim_apply_files — Atomically edit project files
pub mod cc_168;
/// CC-169 · manim_list_scenes — Discover scene candidates without execution
pub mod cc_169;
/// CC-170 · manim_discover_scenes — Discover dynamic scenes in an isolated worker
pub mod cc_170;
/// CC-171 · manim_validate_scene — Validate syntax or run isolated validation
pub mod cc_171;
/// CC-172 · manim_render — Render a scene with an explicit delivery contract
pub mod cc_172;
/// CC-173 · manim_job_status — Read validation/render job status
pub mod cc_173;
/// CC-174 · manim_cancel_job — Cancel an isolated job
pub mod cc_174;
/// CC-175 · manim_preview_frames — Return actual rendered preview frames
pub mod cc_175;
/// CC-176 · manim_propose_dependencies — Propose app-managed dependency changes
pub mod cc_176;
/// CC-177 · manim_expose_controls — Expose optional editable scene parameters
pub mod cc_177;
/// CC-178 · manim_insert_timeline — Insert a verified animation into the timeline
pub mod cc_178;
/// CC-179 · manim_update_timeline — Update an existing animation clip
pub mod cc_179;
/// CC-180 · manim_restore_revision — Restore project source as a new revision
pub mod cc_180;
