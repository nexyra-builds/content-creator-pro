//! Shared scaffold contracts. No application runtime behavior is implemented here.
//!
//! Contract ownership: CCP2-124 (event/provenance), CCP2-145 (money),
//! CCP2-155 (revisioned state), CCP2-156 (effects), CCP2-157 (access policy).
//! Concrete domain schemas and effect execution remain assigned ticket work.

use std::collections::BTreeMap;
use std::fmt;

/// Immutable caller context; the caller supplies time and authorization evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionContext {
    pub workspace_id: String,
    pub client_id: Option<String>,
    pub actor_reference: String,
    pub operation_id: String,
    pub now_utc_ms: i64,
    pub authorization_snapshot: RecordRef,
    pub policy_revision: String,
}

/// Stable reference to a schema-versioned, revisioned record in an authorized store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordRef {
    pub collection: String,
    pub record_id: String,
    pub schema_version: u32,
    pub revision: u64,
}

/// Explicit field values. Null is distinct from a known numeric zero.
/// Provider/domain fields must be validated against the owning ticket's schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldValue {
    Null,
    Boolean(bool),
    Integer(i64),
    Unsigned(u64),
    Decimal { coefficient: i64, scale: u32 },
    Text(String),
    List(Vec<FieldValue>),
    Object(BTreeMap<String, FieldValue>),
}

/// Immutable observed state; its schema and source class retain their meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub reference: RecordRef,
    pub source_class: SourceClass,
    pub fields: BTreeMap<String, FieldValue>,
}

/// Monetary arithmetic uses explicit original currency and minor-unit scale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Money {
    pub minor_units: i64,
    pub currency: String,
    pub minor_unit_scale: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceClass {
    CreatorSource,
    NexyraConfiguration,
    RedirectObservation,
    IndependentWebsite,
    ProviderPlayer,
    SearchAggregate,
    AuthorizedBusiness,
    StatisticalResult,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvidenceGrade {
    Observed,
    Diagnostic,
    Hypothesis,
    ExperimentalResult,
    Forecast,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CapabilityState {
    Supported,
    Unsupported,
    ApprovalRequired,
    AccountDependent,
    Unverified,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutcomeStatus {
    ConfirmedSuccess,
    ConfirmedNonSuccess,
    Pending,
    Unknown,
}

/// A proposed write is not a committed record. The executor applies revision checks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedWrite {
    pub collection: String,
    pub record_id: String,
    pub expected_revision: Option<u64>,
    pub schema_version: u32,
    pub fields: BTreeMap<String, FieldValue>,
}

/// Durable effect intent. Payloads carry references, never raw secret credentials.
/// CCP2-156 owns real dispatch and receipts; adapter tasks own provider contracts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EffectCommand {
    pub owner_ticket: String,
    pub kind: String,
    pub connection_reference: Option<RecordRef>,
    pub operation_key: String,
    pub not_before_utc_ms: Option<i64>,
    pub payload: Snapshot,
}

/// Pending is an error, not a fabricated successful provider or business outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TaskError {
    NotImplemented { ticket: &'static str },
    InvalidInput { field: String, reason: String },
    PermissionDenied { policy_reference: String },
    Conflict { record_reference: String },
    Retryable { operation_reference: String },
    UnknownRemoteOutcome { operation_reference: String },
    Unsupported { capability: String },
}

impl fmt::Display for TaskError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{self:?}")
    }
}

impl std::error::Error for TaskError {}

pub type TaskResult<T> = Result<T, TaskError>;

