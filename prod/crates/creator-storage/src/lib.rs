//! CC-31, CC-32, CC-34, CC-35, CC-36
//! Typed storage operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-31 · Migrate v1 projects without altering the originals
pub mod cc_031;
/// CC-32 · Create a transactional local project and snapshot store
pub mod cc_032;
/// CC-34 · Persist worker jobs and recover expired leases
pub mod cc_034;
/// CC-35 · Relink missing originals by verified identity
pub mod cc_035;
/// CC-36 · Create and reopen portable project bundles
pub mod cc_036;
