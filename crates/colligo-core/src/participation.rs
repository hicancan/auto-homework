//! A roster and committed receipts are enough to calculate progress.
//! Name, response contents and review state do not participate.
use crate::{Counts, Error};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Receipt<Id> {
    pub id: Id,
    pub person: Id,
    pub received_at_ms: i64,
    pub late: bool,
}

#[derive(Debug, Serialize)]
pub struct Participation {
    pub counts: Counts,
    /// Indices into the supplied roster, preserving the organizer's order.
    pub missing: Vec<usize>,
}

/// An absent roster denotes open membership. An empty roster has a known
/// denominator of zero. Off-roster records still belong in record totals.
pub fn participation<'a>(
    roster: Option<&[&str]>,
    receipts: impl IntoIterator<Item = Receipt<&'a str>>,
) -> Result<Participation, Error> {
    let mut people = BTreeMap::new();
    if let Some(members) = roster {
        for &person in members {
            if people.insert(person, None).is_some() {
                return Err(Error::InvalidRoster);
            }
        }
    }
    let mut seen = BTreeMap::new();
    for receipt in receipts {
        if let Some(previous) = seen.insert(receipt.id, receipt) {
            if previous != receipt {
                return Err(Error::ConflictingRecord);
            }
            continue;
        }
        let last = match roster {
            None => people.entry(receipt.person).or_default(),
            Some(_) => match people.get_mut(receipt.person) {
                Some(last) => last,
                None => continue,
            },
        };
        let key = (receipt.received_at_ms, receipt.id);
        if last.is_none_or(|(previous, _)| key > previous) {
            *last = Some((key, receipt.late));
        }
    }
    let missing: Vec<_> = roster
        .unwrap_or_default()
        .iter()
        .enumerate()
        .filter_map(|(i, &id)| people[id].is_none().then_some(i))
        .collect();
    Ok(Participation {
        counts: Counts {
            total: roster.map(<[_]>::len),
            submitted: people.len() - missing.len(),
            missing: roster.map(|_| missing.len()),
            late: people.values().flatten().filter(|(_, late)| *late).count(),
            records: seen.len(),
        },
        missing,
    })
}
