use collect_kit_core::*;
use serde_json::{json, Value};
fn member(id: &str) -> Member {
    Member {
        id: id.into(),
        name: format!("Member {id}"),
    }
}
fn field(kind: FieldKind) -> Field {
    Field {
        id: "answer".into(),
        label: "Question".into(),
        required: true,
        kind,
    }
}
fn collection() -> Collection {
    let fields = vec![field(FieldKind::Text { max_length: 10 })];
    let rounds = vec![
        Round {
            fields: None,
            id: "first".into(),
            roster: Roster::Selected {
                members: vec![member("b"), member("a"), member("c")],
            },
            deadline_ms: Some(100),
            policy: Policy::AllowLate,
        },
        Round {
            fields: None,
            id: "next".into(),
            roster: Roster::Open,
            deadline_ms: None,
            policy: Policy::Strict,
        },
    ];
    Collection {
        id: "survey".into(),
        organization_id: "society".into(),
        title: "Survey".into(),
        status: Status::Published,
        fields,
        rounds,
    }
}
fn answer(v: Value) -> Answers {
    Answers::from([("answer".into(), v)])
}
fn rec(c: &Collection, id: &str, person: &str, time: i64) -> Submission {
    submit(c, "first", id, person, time, answer(json!("yes"))).unwrap()
}
#[test]
fn organization_identity_is_not_a_display_label() {
    let mut o = Organization {
        id: "society".into(),
        name: "The Society".into(),
    };
    assert_eq!(validate_organization(&o), Ok(()));
    o.id = "  ".into();
    assert_eq!(validate_organization(&o), Err(Error::InvalidOrganization));
}
#[test]
fn schema_rejects_duplicate_fields_and_round_ids() {
    let mut c = collection();
    assert_eq!(validate_collection(&c), Ok(()));
    c.fields.push(c.fields[0].clone());
    assert_eq!(validate_collection(&c), Err(Error::InvalidSchema));
    c.fields.pop();
    c.rounds[1].id = "first".into();
    assert_eq!(validate_collection(&c), Err(Error::InvalidRound));
}
#[test]
fn duplicate_id_in_selected_roster_is_not_a_larger_denominator() {
    let mut c = collection();
    c.rounds[0].roster = Roster::Selected {
        members: vec![member("a"), member("a")],
    };
    assert_eq!(progress(&c, "first", &[]), Err(Error::InvalidRoster));
}
#[test]
fn empty_selected_and_open_are_not_the_same() {
    let mut c = collection();
    c.rounds[0].roster = Roster::Selected { members: vec![] };
    let a = progress(&c, "first", &[]).unwrap();
    let b = progress(&c, "next", &[]).unwrap();
    assert_eq!((a.counts.total, a.counts.missing), (Some(0), Some(0)));
    assert_eq!((b.counts.total, b.counts.missing), (None, None));
    assert!(b.missing_members.is_empty());
    let json = serde_json::to_value(b).unwrap();
    assert!(json["counts"]["total"].is_null());
    assert!(json["counts"]["missing"].is_null());
}
#[test]
fn trusted_arrival_has_half_open_deadline() {
    let mut c = collection();
    c.rounds[0].policy = Policy::Strict;
    assert!(!deadline_reached(Some(100), 99));
    assert!(deadline_reached(Some(100), 100));
    assert!(!deadline_reached(None, i64::MAX));
    assert!(!rec(&c, "early", "a", 99).late);
    assert_eq!(
        submit(&c, "first", "s", "a", 100, answer(json!("ok"))),
        Err(Error::RoundClosed)
    );
    c.rounds[0].policy = Policy::AllowLate;
    assert!(rec(&c, "equal", "a", 100).late);
    assert!(rec(&c, "late", "a", 101).late);
}
#[test]
fn closed_round_or_unpublished_collection_always_rejects() {
    let mut c = collection();
    for state in [Status::Draft, Status::Closed] {
        c.status = state;
        assert_eq!(
            submit(&c, "first", "s", "a", 0, answer(json!("ok"))),
            Err(Error::RoundClosed)
        );
    }
    c.status = Status::Published;
    c.rounds[0].policy = Policy::Closed;
    assert!(!accepts_submissions(&c.status, &c.rounds[0], i64::MIN));
}
#[test]
fn reject_off_roster_writes_but_retain_historical_commits() {
    let mut c = collection();
    let history = rec(&c, "old", "b", 0);
    c.rounds[0].roster = Roster::Selected {
        members: vec![member("a")],
    };
    assert_eq!(
        submit(&c, "first", "s", "b", 0, answer(json!("ok"))),
        Err(Error::NotInRoster)
    );
    let report = export(&c, "first", std::slice::from_ref(&history)).unwrap();
    assert_eq!(report.records, vec![history]);
    assert_eq!(
        report.progress.counts,
        Counts {
            total: Some(1),
            submitted: 0,
            missing: Some(1),
            late: 0,
            records: 1
        }
    );
    assert_eq!(report.progress.missing_members, vec![member("a")]);
}
#[test]
fn rounds_do_not_share_submissions_or_deadlines() {
    let c = collection();
    let a = rec(&c, "s", "a", 104);
    let b = submit(&c, "next", "s", "z", 104, answer(json!("ok"))).unwrap();
    assert!(!b.late);
    let mut foreign = a.clone();
    foreign.collection_id = "another".into();
    foreign.person_id = "b".into();
    let records = [a, b, foreign];
    let first = progress(&c, "first", &records).unwrap();
    let next = progress(&c, "next", &records).unwrap();
    assert_eq!(
        first.counts,
        Counts {
            total: Some(3),
            submitted: 1,
            missing: Some(2),
            late: 1,
            records: 1
        }
    );
    assert_eq!(
        next.counts,
        Counts {
            total: None,
            submitted: 1,
            missing: None,
            late: 0,
            records: 1
        }
    );
    assert_eq!(first.missing_members, vec![member("b"), member("c")]);
    assert_eq!(progress(&c, "absent", &records), Err(Error::RoundNotFound));
}
#[test]
fn progress_uses_latest_complete_record_not_review_status_or_row_order() {
    let c = collection();
    let mut first = rec(&c, "r1", "a", 99);
    first.review = Review::Accepted;
    let mut latest = rec(&c, "r2", "a", 99);
    latest.late = true;
    latest.review = Review::Rejected;
    // Migrated records can carry an explicit historical late flag.
    let mut pending = rec(&c, "temp", "b", 101);
    pending.state = SubmissionState::Uploading;
    let mut undone = rec(&c, "undo", "b", 101);
    undone.state = SubmissionState::Withdrawn;
    let mut records = vec![
        latest.clone(),
        undone,
        first.clone(),
        latest.clone(),
        pending,
    ];
    let report = export(&c, "first", &records).unwrap();
    records.reverse();
    assert_eq!(export(&c, "first", &records).unwrap(), report);
    assert_eq!(report.records, vec![first, latest]);
    assert_eq!(
        report.progress.counts,
        Counts {
            total: Some(3),
            submitted: 1,
            missing: Some(2),
            late: 1,
            records: 2
        }
    );
    assert_eq!(
        report.progress.missing_members,
        vec![member("b"), member("c")]
    );
}
#[test]
fn conflicting_versions_require_current_snapshot() {
    let c = collection();
    let a = rec(&c, "a", "a", 1);
    let mut b = a.clone();
    b.state = SubmissionState::Withdrawn;
    assert_eq!(export(&c, "first", &[a, b]), Err(Error::ConflictingRecord));
}
#[test]
fn schema_rejects_unknown_fields_empty_required_and_ambiguous_options() {
    let mut c = collection();
    let mut vals = answer(json!("ok"));
    vals.insert("typo".into(), Value::Null);
    assert_eq!(
        submit(&c, "first", "a", "a", 1, vals),
        Err(Error::InvalidAnswers)
    );
    assert_eq!(
        submit(&c, "first", "a", "a", 1, answer(json!("  "))),
        Err(Error::InvalidAnswers)
    );
    c.fields[0] = field(FieldKind::Select {
        options: vec!["r".into(), "r".into()],
    });
    assert_eq!(validate_collection(&c), Err(Error::InvalidSchema));
}
#[test]
fn typed_fields_validate_then_preserve_original_answers() {
    let mut c = collection();
    let cases = [
        (
            FieldKind::Textarea { max_length: 2 },
            json!("字字"),
            json!("字字字"),
        ),
        (
            FieldKind::Number {
                min: Some(1.),
                max: Some(2.),
            },
            json!(1.25),
            json!(0.5),
        ),
        (FieldKind::Date, json!("2000-02-29"), json!("2100-02-29")),
        (
            FieldKind::Select {
                options: vec!["yes".into()],
            },
            json!("yes"),
            json!("no"),
        ),
        (
            FieldKind::Checkbox {
                options: vec!["x".into()],
            },
            json!(["x"]),
            json!(["x", "x"]),
        ),
        (
            FieldKind::File {
                max_files: 1,
                max_file_bytes: 9,
            },
            json!([{"objectId":"id","name":"r.pdf","size":9}]),
            json!([{"objectId":"id","name":"r.pdf","size":10}]),
        ),
    ];
    for (kind, good, bad) in cases {
        c.fields[0] = field(kind);
        assert_eq!(
            submit(&c, "first", "r", "a", 99, answer(bad)),
            Err(Error::InvalidAnswers)
        );
        let a = answer(good);
        assert_eq!(
            submit(&c, "first", "r", "a", 99, a.clone())
                .unwrap()
                .answers,
            a
        );
    }
}
#[test]
fn file_references_are_typed_and_display_names_are_not_filesystem_paths() {
    let mut c = collection();
    c.fields[0] = field(FieldKind::File {
        max_files: 2,
        max_file_bytes: 9,
    });
    for item in [
        json!([{"objectId":"x","name":"../p.txt","size":4}]),
        json!([{"objectId":"x","name":"a.txt","size":0}]),
        json!([{"url":"file:///path","name":"a.txt","size":1}]),
        json!([{"objectId":"x","name":"a","size":1},{"objectId":"x","name":"b","size":1}]),
    ] {
        assert_eq!(
            submit(&c, "first", "s", "a", 5, answer(item)),
            Err(Error::InvalidAnswers)
        );
    }
}
#[test]
fn optional_fields_can_be_absent_but_required_fields_cannot() {
    let mut c = collection();
    assert_eq!(
        submit(&c, "first", "s", "a", 1, Answers::new()),
        Err(Error::InvalidAnswers)
    );
    c.fields[0].required = false;
    assert!(submit(&c, "first", "s", "a", 1, Answers::new()).is_ok());
}
#[test]
fn wire_shapes_are_stable_and_round_trip() {
    let c = collection();
    let wire = serde_json::to_value(&c).unwrap();
    assert_eq!(wire["organizationId"], "society");
    assert_eq!(wire["rounds"][0]["policy"], "allow-late");
    assert_eq!(wire["rounds"][1]["roster"], json!({"mode":"open"}));
    assert_eq!(
        wire["fields"][0]["kind"],
        json!({"type":"text","maxLength":10})
    );
    assert_eq!(serde_json::from_value::<Collection>(wire).unwrap(), c);
    assert_eq!(
        serde_json::to_value(Error::NotInRoster).unwrap(),
        "NOT_IN_ROSTER"
    );
}

#[test]
fn round_form_overrides_and_export_preserves_each_submission_schema() {
    let mut c = collection();
    let old = rec(&c, "older", "a", 0);
    let mut current = field(FieldKind::Number {
        min: Some(0.),
        max: None,
    });
    current.label = "Quantity".into();
    c.rounds[0].fields = Some(vec![current.clone()]);
    assert_eq!(
        submit(&c, "first", "invalid", "b", 1, answer(json!("yes"))),
        Err(Error::InvalidAnswers)
    );
    let new = submit(&c, "first", "newer", "b", 1, answer(json!(12))).unwrap();
    // Round two still validates against the default schema.
    assert!(submit(&c, "next", "other", "z", 1, answer(json!("yes"))).is_ok());
    let e = export(&c, "first", &[old.clone(), new.clone()]).unwrap();
    assert_eq!(e.fields, vec![current]);
    assert_eq!(e.records, vec![old, new]);
    assert_eq!(e.records[0].fields[0].label, "Question");
    assert_eq!(e.records[1].fields[0].label, "Quantity");
    assert_eq!(e.records[0].answers["answer"], "yes");
    assert_eq!(e.records[1].answers["answer"], 12);
}
#[test]
fn exported_legacy_record_without_a_schema_is_not_mislabeled_with_current_fields() {
    let c = collection();
    let record = rec(&c, "old", "a", 1);
    let mut wire = serde_json::to_value(record).unwrap();
    wire.as_object_mut().unwrap().remove("fields");
    let imported: Submission = serde_json::from_value(wire).unwrap();
    let e = export(&c, "first", &[imported]).unwrap();
    assert!(!e.fields.is_empty());
    assert!(e.records[0].fields.is_empty());
    assert!(serde_json::to_value(&e).unwrap()["records"][0]
        .get("fields")
        .is_none());
}
#[test]
fn duplicate_ids_rejected_in_round_overrides_but_equal_labels_do_not_merge_fields() {
    let mut c = collection();
    let mut one = field(FieldKind::Text { max_length: 20 });
    let mut two = one.clone();
    c.rounds[0].fields = Some(vec![one.clone(), two.clone()]);
    assert_eq!(validate_collection(&c), Err(Error::InvalidSchema));
    one.id = "left".into();
    two.id = "right".into();
    c.rounds[0].fields = Some(vec![one, two]);
    let a = Answers::from([("left".into(), json!("x")), ("right".into(), json!("y"))]);
    let r = submit(&c, "first", "s", "a", 1, a.clone()).unwrap();
    let e = export(&c, "first", &[r]).unwrap();
    assert_eq!(e.records[0].fields.len(), 2);
    assert_eq!(e.records[0].answers, a);
}

#[test]
fn lifecycle_transitions_are_forward_only_and_retryable() {
    use Status::{Closed, Draft, Published};
    let states = [Draft, Published, Closed];
    for from in &states {
        let mut original = collection();
        original.status = from.clone();
        for to in &states {
            let result = transition(&original, to.clone());
            if from == to || matches!((from, to), (Draft, Published) | (Published, Closed)) {
                let mut expected = original.clone();
                expected.status = to.clone();
                assert_eq!(result.unwrap(), expected);
                assert_eq!(transition(&expected, to.clone()), Ok(expected));
            } else {
                assert_eq!(result, Err(Error::InvalidTransition));
            }
        }
    }
    assert_eq!(
        serde_json::to_value(Error::InvalidTransition).unwrap(),
        "INVALID_TRANSITION"
    );
}

#[test]
fn lifecycle_controls_new_writes_but_preserves_progress_and_exports() {
    let mut draft = collection();
    draft.status = Status::Draft;
    assert_eq!(
        submit(&draft, "first", "s", "a", 1, answer(json!("ok"))),
        Err(Error::RoundClosed)
    );
    let published = transition(&draft, Status::Published).unwrap();
    let records = [rec(&published, "s", "a", 1)];
    let closed = transition(&published, Status::Closed).unwrap();
    assert_eq!(
        submit(&closed, "first", "t", "b", 2, answer(json!("ok"))),
        Err(Error::RoundClosed)
    );
    assert_eq!(
        export(&published, "first", &records).unwrap(),
        export(&closed, "first", &records).unwrap()
    );
    draft.fields.clear();
    assert_eq!(
        transition(&draft, Status::Published),
        Err(Error::InvalidSchema)
    );
}

#[test]
fn projection_needs_no_personal_or_answer_fields() {
    let c = collection();
    let records = vec![
        rec(&c, "x", "b", 101),
        rec(&c, "y", "a", 90),
        rec(&c, "z", "a", 95),
    ];
    let receipts = records.iter().rev().map(|s| Receipt {
        id: s.id.as_str(),
        person: s.person_id.as_str(),
        received_at_ms: s.received_at_ms,
        late: s.late,
    });
    let result = participation(Some(&["b", "a", "c"]), receipts).unwrap();
    let full = progress(&c, "first", &records).unwrap();
    assert_eq!(full.counts, result.counts);
    assert_eq!(full.missing_members, [member("c")]);
    assert_eq!(result.missing, [2]);
}
