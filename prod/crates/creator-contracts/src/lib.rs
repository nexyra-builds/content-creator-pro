//! CC-04 / CC-02. Shared domain values for the roadmap entry points.
//! Runtime worker transport lives in creator-ipc. Application-facing errors
//! never count an open roadmap slot as a successful operation.
#![forbid(unsafe_code)]
pub mod domain;

#[derive(Debug, Default)]
/// CC-04. Review and edit identity for an operation, independent of UI objects.
/// Omit revision and project only for actions outside a project.
pub struct TaskContext {
    pub project: Option<u128>,
    pub revision: Option<u64>,
    pub job: Option<u128>,
    pub cancelled: std::sync::atomic::AtomicBool,
}
/// CC-04, CC-54. Replace an unimplemented path with real domain errors when wired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Pending(&'static str),
    Cancelled(&'static str),
    Invalid(&'static str),
    /// CC-29.04. Retry the unchanged revision with new parents or fixed-time pins.
    Reassign(Vec<u128>),
    Unavailable(&'static str),
}
impl TaskContext {
    /// CC-04. Stubs have no side effects and cannot manufacture acceptance evidence.
    pub fn pending<T>(&self, ticket: &'static str) -> Result<T, Failure> {
        if self.cancelled.load(std::sync::atomic::Ordering::Acquire) {
            Err(Failure::Cancelled(ticket))
        } else {
            Err(Failure::Pending(ticket))
        }
    }
}
