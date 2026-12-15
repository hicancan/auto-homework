use collect_kit_framework::{dispatch, PortError, PortResult, Ports, Session, COMMANDS};
use serde_json::{json, Value};
use std::collections::{BTreeSet, VecDeque};

fn cases() -> Vec<Value> {
    serde_json::from_str(include_str!("../../../tests/interop/lifecycle.json")).unwrap()
}
fn subset(value: &Value, wanted: &Value) {
    if let Some(obj) = wanted.as_object() {
        for (k, v) in obj {
            assert!(value.get(k).is_some(), "{k} absent");
            subset(&value[k], v)
        }
    } else {
        assert_eq!(value, wanted)
    }
}
struct Mock(VecDeque<Value>);
impl Mock {
    fn run(&mut self, port: &str, method: &str, args: &Value) -> PortResult {
        let fx = self.0.pop_front().expect("extra effect");
        assert_eq!(fx["port"], port);
        assert_eq!(fx["method"], method);
        if let Some(want) = fx.get("check") {
            subset(args, want)
        }
        if let Some(err) = fx.get("error") {
            Err(serde_json::from_value::<PortError>(err.clone()).unwrap())
        } else {
            Ok(fx["value"].clone())
        }
    }
}
impl Ports for Mock {
    fn identity(&mut self, m: &str, a: &Value) -> PortResult {
        self.run("identity", m, a)
    }
    fn records(&mut self, m: &str, a: &Value) -> PortResult {
        self.run("records", m, a)
    }
    fn objects(&mut self, m: &str, a: &Value) -> PortResult {
        self.run("objects", m, a)
    }
    fn clock(&mut self, m: &str, a: &Value) -> PortResult {
        self.run("clock", m, a)
    }
    fn mail(&mut self, m: &str, a: &Value) -> PortResult {
        self.run("mail", m, a)
    }
}
#[test]
fn shared_host_lifecycle() {
    for case in cases() {
        let mut ports = Mock(case["effects"].as_array().unwrap().clone().into());
        let actual: Value =
            serde_json::from_str(&dispatch(&case["request"].to_string(), &mut ports)).unwrap();
        subset(&actual, &case["expect"]);
        assert!(ports.0.is_empty(), "{}", case["title"]);
    }
}
#[test]
fn command_table_has_exactly_the_exercised_commands() {
    let t: Value = serde_json::from_str(COMMANDS).unwrap();
    assert_eq!(t["version"], 1);
    let commands: BTreeSet<_> = t["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(t["commands"].as_array().unwrap().len(), commands.len());
    let used: BTreeSet<_> = cases()
        .iter()
        .map(|x| x["request"]["command"]["name"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(commands, used);
}
#[test]
fn stale_reply_stops_the_session() {
    let mut s = Session::begin(&cases()[0]["request"].to_string());
    let first = s.current();
    assert_eq!(s.current(), first);
    let result = s.resume(r#"{"id":99,"status":"ok","value":null}"#);
    assert_eq!(
        serde_json::from_str::<Value>(&result).unwrap(),
        json!({"version":1,"status":"error","code":"INVALID_PORT_REPLY"})
    );
    assert_eq!(s.resume(r#"{"id":1,"status":"ok","value":null}"#), result);
}

#[test]
fn malformed_receipt_reply_retains_the_committed_submission() {
    let c = cases()
        .into_iter()
        .find(|c| c["title"] == "commit verified attachment then enqueue receipt")
        .unwrap();
    let mut s = Session::begin(&c["request"].to_string());
    let fxs = c["effects"].as_array().unwrap();
    for (i, fx) in fxs.iter().enumerate().take(fxs.len() - 1) {
        s.resume(&json!({"id":i+1,"status":"ok","value":fx["value"]}).to_string());
    }
    assert_eq!(
        serde_json::from_str::<Value>(&s.current()).unwrap()["effect"]["port"],
        "mail"
    );
    let terminal: Value = serde_json::from_str(&s.resume("incomplete reply")).unwrap();
    subset(
        &terminal,
        &json!({"status":"ok","value":{"submission":{"id":"s1"},"receiptQueued":false}}),
    );
}
