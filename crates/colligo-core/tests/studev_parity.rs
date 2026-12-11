// Differential projections for the *same* JSON vectors exercised in Node against
// pinned StuDev source. This tests shared semantics, not equivalent public HTTP APIs.
use colligo_core::*;
use serde_json::{json, Value};

const FIXTURE: &str = include_str!("../../../tests/compat/studev-vectors.json");
fn text(v: &Value) -> &str {
    v.as_str().expect("fixture string")
}
fn flag(v: &Value) -> bool {
    v.as_bool().expect("fixture flag")
}
fn instant(s: &str) -> i64 {
    // Only the fixture's civil date and UTC timestamps are accepted; no dependency
    // on the machine timezone/calendar. Do not use this tiny parser in a host.
    let hms = s
        .strip_prefix("2026-12-11T")
        .unwrap()
        .strip_suffix('Z')
        .unwrap();
    let hms = hms.strip_suffix(".000").unwrap_or(hms);
    let time: Vec<i64> = hms.split(':').map(|part| part.parse().unwrap()).collect();
    1796947200000 + (time[0] * 3600 + time[1] * 60 + time[2]) * 1000
}
fn mock_round() -> Round {
    serde_json::from_value(
        json!({"id":"r","roster":{"mode":"open"},"deadlineMs":null,"policy":"strict"}),
    )
    .unwrap()
}
#[test]
fn shared_studev_progress_and_cutoff_vectors() {
    let fixture: Value = serde_json::from_str(FIXTURE).unwrap();
    let mut counts = [0, 0, 0];
    for vector in fixture["vectors"].as_array().unwrap() {
        let name = text(&vector["case"]);
        let a = vector["args"].as_array().unwrap();
        let expected = &vector["expected"];
        match text(&vector["operation"]) {
            "deadlineReached" => {
                assert_eq!(
                    deadline_reached(Some(instant(text(&a[0]))), a[1].as_i64().unwrap()),
                    flag(expected),
                    "{name}"
                );
                counts[0] += 1;
            }
            "roundAcceptsSubmissions" => {
                let mut r = mock_round();
                r.policy = serde_json::from_value(a[1]["policy"].clone()).unwrap();
                r.deadline_ms = Some(instant(text(&a[1]["deadline"])));
                let state = serde_json::from_value(a[0]["status"].clone()).unwrap();
                assert_eq!(
                    accepts_submissions(&state, &r, a[2].as_i64().unwrap()),
                    flag(expected),
                    "{name}"
                );
                counts[1] += 1;
            }
            "collectionProgress" => {
                // Normalize per-record identity and turn complete/incomplete from
                // the legacy field snapshot into a domain commitment. No counts,
                // late decision, latest-row selection or missing subtraction here.
                let mut roster: Vec<Member> = vec![];
                let mut records = vec![];
                for row in a[0].as_array().unwrap() {
                    let id = text(&row["studentId"]);
                    if flag(&row["expected"]) && !roster.iter().any(|m| m.id == id) {
                        roster.push(Member {
                            id: id.into(),
                            name: id.into(),
                        });
                    }
                    if let Some(sub) = row["submissionId"].as_str() {
                        let status = text(&row["status"]);
                        let complete = row["complete"]
                            .as_bool()
                            .unwrap_or(status != "uploading" && status != "missing");
                        records.push(serde_json::from_value::<Submission>(json!({
                            "id":sub,"collectionId":"c","roundId":"r","personId":id,
                            "receivedAtMs":row["submittedAt"].as_str().filter(|s|!s.is_empty()).map(instant).unwrap_or(0),
                            "late":flag(&row["late"]),"state":if complete{"committed"}else{"uploading"},
                            "review":match status{"rejected"=>"rejected","accepted"=>"accepted",_=>"pending"}, "answers":{}
                        })).unwrap());
                    }
                }
                // Same-person submissions from another round must not leak into this round.
                records.push(serde_json::from_value(json!({"id":"noise","collectionId":"c","roundId":"other","personId":"B","receivedAtMs":i64::MAX,"late":true,"state":"committed","review":"accepted","answers":{}})).unwrap());
                let mut r = mock_round();
                if flag(&a[1]) {
                    r.roster = Roster::Selected { members: roster };
                }
                let mut other = mock_round();
                other.id = "other".into();
                let c = Collection {
                    id: "c".into(),
                    organization_id: "o".into(),
                    title: "T".into(),
                    status: Status::Published,
                    fields: vec![Field {
                        id: "f".into(),
                        label: "F".into(),
                        required: false,
                        kind: FieldKind::Text { max_length: 20 },
                    }],
                    rounds: vec![r, other],
                };
                let result = progress(&c, "r", &records).unwrap();
                assert_eq!(json!(result.counts), expected["counts"], "{name}");
                let missing: Vec<_> = result.missing_members.into_iter().map(|m| m.id).collect();
                let want: Vec<_> = expected["missingRows"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| text(&r["studentId"]))
                    .collect();
                assert_eq!(missing, want, "{name}");
                counts[2] += 1;
            }
            _ => continue, // formatting/organization-only vectors have no generic equivalent
        }
    }
    assert_eq!(counts, [3, 6, 5], "unexpected number of differential cases");
}
