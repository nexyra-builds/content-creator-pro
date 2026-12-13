//! CC-47, CC-48, CC-49, CC-50, CC-51, CC-52, CC-53, CC-54, CC-55, CC-56, CC-57, CC-58, CC-59, CC-61, CC-62
//! Typed ui operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-47 · Qualify the native Rust UI on every platform
pub mod cc_047;
/// CC-48 · Implement the Nexyra visual tokens and type system
pub mod cc_048;
/// CC-49 · Build the reference workspace and adaptive layouts
pub mod cc_049;
/// CC-50 · Restore the brand-only viewer and safe New Video flow
pub mod cc_050;
/// CC-51 · Wire header, rail and searchable two-column assets
pub mod cc_051;
/// CC-52 · Connect playback transport and inspection-only navigation
pub mod cc_052;
/// CC-53 · Implement the timeline chooser and nested inspector
pub mod cc_053;
/// CC-54 · Surface asynchronous jobs and recoverable UI errors
pub mod cc_054;
/// CC-55 · Centralize commands and editable keyboard shortcuts
pub mod cc_055;
/// CC-56 · Expose semantic navigation and assistive editing
pub mod cc_056;
/// CC-57 · Externalize and qualify multilingual UI catalogs
pub mod cc_057;
/// CC-58 · Implement interruptible liquid transitions in Rust
pub mod cc_058;
/// CC-59 · Measure native frame pacing and editing latency
pub mod cc_059;
/// CC-61 · Teach first-time users one reversible edit
pub mod cc_061;
/// CC-62 · Support searchable commands and workspace layouts
pub mod cc_062;
