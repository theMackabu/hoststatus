use serde_json::value::Value;
use std::time::Duration;
use tide::prelude::*;
use tide::Response;

pub(crate) fn error(code: u16, message: &str) -> tide::Result {
    let error = json!({"error": message});
    Ok(Response::builder(code).body(error).build())
}

pub(crate) fn get_ms(duration: Duration) -> Value {
    let ms = duration.as_secs_f64() * 1000.0;
    match duration.as_nanos() {
        0 => Value::Null,
        _ => format!("{ms:.3}ms").into(),
    }
}
