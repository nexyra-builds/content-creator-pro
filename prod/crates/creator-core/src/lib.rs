//! CC-26, CC-27, CC-28, CC-29, CC-30, CC-33
//! Typed core operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-26 · Represent source, sequence and sample clocks exactly
pub mod cc_026;
/// CC-27 · Identify media separately from timeline occurrences
pub mod cc_027;
/// CC-28 · Map source events through constant and variable retiming
pub mod cc_028;
/// CC-29 · Connect timeline elements and nested scenes to their anchors
pub mod cc_029;
/// CC-30 · Define a project-owned v2 document
pub mod cc_030;
/// CC-33 · Commit edits through one reversible Rust command path
pub mod cc_033;
/// CC-26. Checked primitives for timeline and media clocks.
pub mod time;
