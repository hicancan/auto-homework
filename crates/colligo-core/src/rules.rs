use crate::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

fn id(value: &str) -> bool {
    !value.is_empty() && value.trim() == value && !value.chars().any(char::is_control)
}
fn named(value: &str) -> bool {
    !value.trim().is_empty()
}
fn unique<'a>(values: impl IntoIterator<Item = &'a str>) -> bool {
    let mut seen = BTreeSet::new();
    values
        .into_iter()
        .all(|value| id(value) && seen.insert(value))
}

pub fn validate_organization(org: &Organization) -> Result<(), Error> {
    if id(&org.id) && named(&org.name) {
        Ok(())
    } else {
        Err(Error::InvalidOrganization)
    }
}

pub fn validate_collection(collection: &Collection) -> Result<(), Error> {
    if !id(&collection.id) || !id(&collection.organization_id) || !named(&collection.title) {
        return Err(Error::InvalidCollection);
    }
    validate_fields(&collection.fields)?;
    if collection.rounds.is_empty() || !unique(collection.rounds.iter().map(|r| r.id.as_str())) {
        return Err(Error::InvalidRound);
    }
    for round in &collection.rounds {
        if let Some(fields) = &round.fields {
            validate_fields(fields)?;
        }
        if let Roster::Selected { members } = &round.roster {
            if !unique(members.iter().map(|member| member.id.as_str()))
                || members.iter().any(|member| !named(&member.name))
            {
                return Err(Error::InvalidRoster);
            }
        }
    }
    Ok(())
}

pub fn deadline_reached(deadline_ms: Option<i64>, received_at_ms: i64) -> bool {
    deadline_ms.is_some_and(|d| received_at_ms >= d)
}

/// Advance the collection lifecycle without modifying any other fields.
/// Repeating the current status is idempotent. The framework is responsible
/// for authorization and conditional persistence of the returned snapshot.
pub fn transition(collection: &Collection, next: Status) -> Result<Collection, Error> {
    validate_collection(collection)?;
    if collection.status != next
        && !matches!(
            (&collection.status, &next),
            (Status::Draft, Status::Published) | (Status::Published, Status::Closed)
        )
    {
        return Err(Error::InvalidTransition);
    }
    let mut result = collection.clone();
    result.status = next;
    Ok(result)
}

pub fn accepts_submissions(status: &Status, round: &Round, received_at_ms: i64) -> bool {
    *status == Status::Published
        && match round.policy {
            Policy::Closed => false,
            Policy::AllowLate => true,
            Policy::Strict => !deadline_reached(round.deadline_ms, received_at_ms),
        }
}

fn round<'a>(collection: &'a Collection, round_id: &str) -> Result<&'a Round, Error> {
    collection
        .rounds
        .iter()
        .find(|r| r.id == round_id)
        .ok_or(Error::RoundNotFound)
}

fn valid_date(date: &str) -> bool {
    let b = date.as_bytes();
    if b.len() != 10
        || b[4] != b'-'
        || b[7] != b'-'
        || !b
            .iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
    {
        return false;
    }
    let y: u32 = date[..4].parse().unwrap();
    let m: u32 = date[5..7].parse().unwrap();
    let d: u32 = date[8..].parse().unwrap();
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    (1..=days).contains(&d)
}

fn answer_valid(field: &Field, value: Option<&Value>) -> bool {
    let Some(v) = value.filter(|x| !x.is_null()) else {
        return !field.required;
    };
    match &field.kind {
        FieldKind::Text { max_length } | FieldKind::Textarea { max_length } => v
            .as_str()
            .is_some_and(|s| (!field.required || named(s)) && s.chars().count() <= *max_length),
        FieldKind::Number { min, max } => v.as_f64().is_some_and(|n| {
            n.is_finite() && min.iter().all(|&m| n >= m) && max.iter().all(|&m| n <= m)
        }),
        FieldKind::Select { options } => v
            .as_str()
            .is_some_and(|s| (!field.required && s.is_empty()) || options.iter().any(|o| o == s)),
        FieldKind::Date => v
            .as_str()
            .is_some_and(|s| (!field.required && s.is_empty()) || valid_date(s)),
        FieldKind::Checkbox { options } => v.as_array().is_some_and(|items| {
            let mut seen = BTreeSet::new();
            (!field.required || !items.is_empty())
                && items.iter().all(|v| {
                    v.as_str()
                        .is_some_and(|s| seen.insert(s) && options.iter().any(|o| o == s))
                })
        }),
        FieldKind::File {
            max_files,
            max_file_bytes,
        } => v.as_array().is_some_and(|items| {
            let mut seen = BTreeSet::new();
            items.len() <= *max_files
                && (!field.required || !items.is_empty())
                && items.iter().all(|item| {
                    serde_json::from_value::<Attachment>(item.clone()).is_ok_and(|a| {
                        id(&a.object_id)
                            && seen.insert(a.object_id)
                            && named(&a.name)
                            && a.name != "."
                            && a.name != ".."
                            && !a
                                .name
                                .chars()
                                .any(|c| c == '/' || c == '\\' || c.is_control())
                            && a.size > 0
                            && a.size <= *max_file_bytes
                    })
                })
        }),
    }
}

/// After a host has resolved the actor and verified attachment objects, create
/// a candidate record. Atomic creation, idempotency and persistence belong to
/// the framework's record port; this function performs no side effects.
pub fn submit(
    collection: &Collection,
    round_id: &str,
    submission_id: &str,
    person_id: &str,
    received_at_ms: i64,
    answers: Answers,
) -> Result<Submission, Error> {
    validate_collection(collection)?;
    let r = round(collection, round_id)?;
    if !id(submission_id) || !id(person_id) {
        return Err(Error::InvalidSubmission);
    }
    if !accepts_submissions(&collection.status, r, received_at_ms) {
        return Err(Error::RoundClosed);
    }
    if matches!(&r.roster, Roster::Selected{members} if !members.iter().any(|m| m.id==person_id)) {
        return Err(Error::NotInRoster);
    }
    let fields = r.fields.as_deref().unwrap_or(&collection.fields);
    if answers
        .keys()
        .any(|key| !fields.iter().any(|field| &field.id == key))
        || fields
            .iter()
            .any(|field| !answer_valid(field, answers.get(&field.id)))
    {
        return Err(Error::InvalidAnswers);
    }
    Ok(Submission {
        id: submission_id.into(),
        collection_id: collection.id.clone(),
        round_id: round_id.into(),
        person_id: person_id.into(),
        received_at_ms,
        late: deadline_reached(r.deadline_ms, received_at_ms),
        state: SubmissionState::Committed,
        review: Review::Pending,
        fields: fields.to_vec(),
        answers,
    })
}

/// The input is a snapshot (one current version per record). Exact duplicate
/// rows are tolerated; conflicting versions are an error, never arbitrarily
/// selected by iteration order. Ignore other collections and other rounds.
fn effective<'a>(
    collection: &Collection,
    round: &Round,
    records: &'a [Submission],
) -> Result<Vec<&'a Submission>, Error> {
    let mut by_id: BTreeMap<&str, &Submission> = BTreeMap::new();
    for entry in records
        .iter()
        .filter(|s| s.collection_id == collection.id && s.round_id == round.id)
    {
        if !id(&entry.id) || !id(&entry.person_id) {
            return Err(Error::InvalidSubmission);
        }
        if matches!(by_id.insert(&entry.id,entry), Some(prev) if prev!=entry) {
            return Err(Error::ConflictingRecord);
        }
    }
    let mut entries: Vec<_> = by_id
        .into_values()
        .filter(|s| s.state == SubmissionState::Committed)
        .collect();
    entries.sort_by(|a, b| (a.received_at_ms, &a.id).cmp(&(b.received_at_ms, &b.id)));
    Ok(entries)
}

fn summarize(round: &Round, entries: &[&Submission]) -> Progress {
    let selected: Option<BTreeSet<&str>> = match &round.roster {
        Roster::Open => None,
        Roster::Selected { members } => Some(members.iter().map(|m| m.id.as_str()).collect()),
    };
    // Entries are sorted by (arrival time, ID); the last effective record per
    // person controls timeliness. Off-roster historical records remain exportable.
    let mut latest = BTreeMap::new();
    for entry in entries {
        if selected
            .as_ref()
            .is_none_or(|s| s.contains(entry.person_id.as_str()))
        {
            latest.insert(entry.person_id.as_str(), entry.late);
        }
    }
    let missing_members: Vec<_> = match &round.roster {
        Roster::Open => vec![],
        Roster::Selected { members } => members
            .iter()
            .filter(|m| !latest.contains_key(m.id.as_str()))
            .cloned()
            .collect(),
    };
    Progress {
        counts: Counts {
            total: selected.as_ref().map(BTreeSet::len),
            submitted: latest.len(),
            missing: selected.map(|_| missing_members.len()),
            late: latest.values().filter(|b| **b).count(),
            records: entries.len(),
        },
        missing_members,
    }
}

pub fn progress(
    collection: &Collection,
    round_id: &str,
    records: &[Submission],
) -> Result<Progress, Error> {
    validate_collection(collection)?;
    let r = round(collection, round_id)?;
    Ok(summarize(r, &effective(collection, r, records)?))
}

pub fn export(
    collection: &Collection,
    round_id: &str,
    records: &[Submission],
) -> Result<Export, Error> {
    validate_collection(collection)?;
    let r = round(collection, round_id)?;
    let entries = effective(collection, r, records)?;
    Ok(Export {
        organization_id: collection.organization_id.clone(),
        collection_id: collection.id.clone(),
        round_id: r.id.clone(),
        fields: r.fields.as_deref().unwrap_or(&collection.fields).to_vec(),
        progress: summarize(r, &entries),
        records: entries.into_iter().cloned().collect(),
    })
}

fn validate_fields(fields: &[Field]) -> Result<(), Error> {
    if fields.is_empty() || !unique(fields.iter().map(|field| field.id.as_str())) {
        return Err(Error::InvalidSchema);
    }
    for field in fields {
        let valid = match &field.kind {
            FieldKind::Text { max_length } | FieldKind::Textarea { max_length } => *max_length > 0,
            FieldKind::Number { min, max } => {
                min.iter().chain(max).all(|v| v.is_finite())
                    && !matches!((min,max),(Some(a),Some(b)) if a > b)
            }
            FieldKind::Select { options } | FieldKind::Checkbox { options } => {
                !options.is_empty() && unique(options.iter().map(String::as_str))
            }
            FieldKind::File {
                max_files,
                max_file_bytes,
            } => *max_files > 0 && *max_file_bytes > 0,
            FieldKind::Date => true,
        };
        if !named(&field.label) || !valid {
            return Err(Error::InvalidSchema);
        }
    }
    Ok(())
}
