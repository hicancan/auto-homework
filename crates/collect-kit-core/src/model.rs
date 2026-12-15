use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Organization {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Member {
    pub id: String,
    pub name: String,
}

/// Open has no known denominator; selected preserves organizer roster order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Roster {
    Open,
    Selected { members: Vec<Member> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    Draft,
    Published,
    Closed,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Policy {
    Strict,
    AllowLate,
    Closed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Collection {
    pub id: String,
    pub organization_id: String,
    pub title: String,
    pub status: Status,
    pub fields: Vec<Field>,
    pub rounds: Vec<Round>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Round {
    pub id: String,
    /// Omitted rounds inherit the collection's default form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<Field>>,
    pub roster: Roster,
    pub deadline_ms: Option<i64>,
    pub policy: Policy,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Field {
    pub id: String,
    pub label: String,
    pub required: bool,
    pub kind: FieldKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum FieldKind {
    Text {
        max_length: usize,
    },
    Textarea {
        max_length: usize,
    },
    Number {
        min: Option<f64>,
        max: Option<f64>,
    },
    Select {
        options: Vec<String>,
    },
    Checkbox {
        options: Vec<String>,
    },
    Date,
    File {
        max_files: usize,
        max_file_bytes: u64,
    },
}

/// Only a host-verified opaque object key, display name and byte count cross
/// the domain boundary. No URLs, storage credentials or local paths required.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Attachment {
    pub object_id: String,
    pub name: String,
    pub size: u64,
}

/// Keys are schema field IDs. File answers are arrays of Attachment; all
/// scalar/selection answers retain their JSON type.
pub type Answers = BTreeMap<String, serde_json::Value>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SubmissionState {
    Uploading,
    Committed,
    Withdrawn,
}

/// Review is separate from commitment and timeliness. A rejected but
/// complete submission still counts as submitted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Review {
    Pending,
    Accepted,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Submission {
    pub id: String,
    pub collection_id: String,
    pub round_id: String,
    pub person_id: String,
    pub received_at_ms: i64,
    pub late: bool,
    pub state: SubmissionState,
    pub review: Review,
    /// Actual schema used to validate this record. Empty means unavailable for
    /// imported legacy data; never fill it from the current form on export.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    pub answers: Answers,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Counts {
    pub total: Option<usize>,
    pub submitted: usize,
    pub missing: Option<usize>,
    pub late: usize,
    pub records: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Progress {
    pub counts: Counts,
    pub missing_members: Vec<Member>,
}

/// Deterministic, lossless record-level export input (not a spreadsheet or
/// archive). A host may render it, but does not recalculate completeness.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Export {
    pub organization_id: String,
    pub collection_id: String,
    pub round_id: String,
    pub fields: Vec<Field>,
    pub progress: Progress,
    pub records: Vec<Submission>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Error {
    InvalidOrganization,
    InvalidCollection,
    InvalidTransition,
    InvalidRound,
    InvalidRoster,
    InvalidSchema,
    RoundNotFound,
    RoundClosed,
    NotInRoster,
    InvalidSubmission,
    InvalidAnswers,
    ConflictingRecord,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
