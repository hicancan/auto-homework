//! Projections for hosts that already own an authenticated record store.
use collect_kit_core::{
    accepts_at, answer_valid, deadline_reached, participation, Field, Policy, Receipt, Status,
};
use serde_json::Value;
use wasm_bindgen::prelude::*;

fn invalid(_: serde_json::Error) -> JsError {
    JsError::new("Invalid collection projection")
}

#[wasm_bindgen]
pub fn cutoff(deadline: Option<f64>, now: f64) -> bool {
    deadline_reached(deadline.map(|d| d as i64), now as i64)
}

#[wasm_bindgen]
pub fn accepting(window: &str) -> Result<bool, JsError> {
    let (status, policy, deadline, now): (Status, Policy, Option<i64>, i64) =
        serde_json::from_str(window).map_err(invalid)?;
    Ok(accepts_at(&status, &policy, deadline, now))
}

#[wasm_bindgen]
pub fn progress(input: &str) -> Result<String, JsError> {
    let (roster, receipts): (Option<Vec<String>>, Vec<Receipt<String>>) =
        serde_json::from_str(input).map_err(invalid)?;
    let ids = roster
        .as_ref()
        .map(|v| v.iter().map(String::as_str).collect::<Vec<_>>());
    let events = receipts.iter().map(|r| Receipt {
        person: r.person.as_str(),
        id: r.id.as_str(),
        received_at_ms: r.received_at_ms,
        late: r.late,
    });
    let result = participation(ids.as_deref(), events).map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&result).map_err(invalid)
}

#[wasm_bindgen]
pub fn valid(field: &str, answer: &str) -> Result<bool, JsError> {
    let definition: Field = serde_json::from_str(field).map_err(invalid)?;
    let value: Value = serde_json::from_str(answer).map_err(invalid)?;
    Ok(answer_valid(&definition, Some(&value)))
}
