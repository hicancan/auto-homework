//! Print the full effect/reply transcript for comparison with other adapters.
use collect_kit_framework::Session;
use serde_json::{json, Value};
use std::io::{self, Read};
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    let mut out = Vec::new();
    for c in cases {
        let mut s = Session::begin(&c["request"].to_string());
        let mut steps = vec![serde_json::from_str::<Value>(&s.current()).unwrap()];
        for (i, fx) in c["effects"].as_array().unwrap().iter().enumerate() {
            let mut reply = if let Some(code) = fx.get("error") {
                json!({"status":"error","code":code})
            } else {
                json!({"status":"ok","value":fx["value"]})
            };
            reply["id"] = json!(i + 1);
            steps.push(serde_json::from_str(&s.resume(&reply.to_string())).unwrap());
        }
        out.push(steps);
    }
    println!("{}", json!(out));
}
