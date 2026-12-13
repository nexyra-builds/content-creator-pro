//! CC-04, CC-06, CC-07, CC-08
//! Typed platform operations. Each module owns a single Jira contract.
#![forbid(unsafe_code)]
/// CC-04 · Define typed Rust commands and supervision across workers
pub mod cc_004;
/// CC-06 · Enforce free local operation without artificial quotas
pub mod cc_006;
/// CC-07 · Keep publisher branding out of every export
pub mod cc_007;
/// CC-08 · Create native desktop and worker entry points
pub mod cc_008;
