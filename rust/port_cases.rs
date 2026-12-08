//! Replays the cases rust-anything recorded from the Python originals against the Rust apps'
//! `port.rs`, so the recordings keep guarding behaviour after the Python bindings were deleted.
//! Values use the recorder's encoding: `{"$tuple": [..]}`, `{"$float": "5.0"}` (a float that
//! looks like an int), `{"$num": "NaN"}`. Every recorded case must run: one whose arguments don't
//! fit the Rust signature fails the test.
#![allow(dead_code, reason = "each app uses only the helpers its port needs")]

use serde_json::{Value, json};

pub struct Case {
    pub func: String,
    pub args: Vec<Value>,
    pub want: Result<Value, String>,
}

pub fn cases(jsonl: &str) -> Vec<Case> {
    jsonl
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let d: Value = serde_json::from_str(l).expect("cases.jsonl line is JSON");
            let want = match d.get("error") {
                Some(e) => Err(e.as_str().unwrap_or_default().to_owned()),
                None => Ok(d["ok"].clone()),
            };
            let args = d["args"].as_array().cloned().unwrap_or_default();
            Case {
                func: d["fn"].as_str().unwrap_or_default().to_owned(),
                args,
                want,
            }
        })
        .collect()
}

pub fn f64_arg(v: &Value) -> Option<f64> {
    if v.is_boolean() {
        return None;
    }
    if let Some(f) = v.as_f64() {
        return Some(f);
    }
    let s = v.get("$float").or_else(|| v.get("$num"))?.as_str()?;
    match s {
        "NaN" => Some(f64::NAN),
        "Infinity" => Some(f64::INFINITY),
        "-Infinity" => Some(f64::NEG_INFINITY),
        _ => s.parse().ok(),
    }
}

pub fn i64_arg(v: &Value) -> Option<i64> {
    v.as_i64()
}

pub fn str_arg(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

pub fn bool_arg(v: &Value) -> Option<bool> {
    v.as_bool()
}

pub fn vec_arg(v: &Value) -> Option<Vec<Value>> {
    v.as_array().cloned()
}

/// A float result as the recorder writes Python floats.
pub fn float_val(f: f64) -> Value {
    if f.is_nan() {
        json!({"$num": "NaN"})
    } else if f.is_infinite() {
        json!({"$num": if f > 0.0 { "Infinity" } else { "-Infinity" }})
    } else if f.fract() == 0.0 {
        json!({"$float": format!("{f:?}")})
    } else {
        json!(f)
    }
}

/// Runs every case through `call` (None = its arguments don't fit the Rust signature) and fails
/// listing the mismatches. Returns how many cases ran.
pub fn replay(
    jsonl: &str,
    call: impl Fn(&str, &[Value]) -> Option<Result<Value, String>>,
) -> usize {
    let (mut ran, mut bad, all) = (0, Vec::new(), cases(jsonl));
    let total = all.len();
    for c in all {
        let Some(got) = call(&c.func, &c.args) else {
            continue;
        };
        ran += 1;
        // errors match on their class ("KeyError"), as rust-anything compared them
        let class = |e: &String| e.split(':').next().unwrap_or_default().to_owned();
        let same = match (&got, &c.want) {
            (Err(g), Err(w)) => class(g) == class(w),
            _ => got == c.want,
        };
        if !same {
            bad.push(format!(
                "{}({:?}): want {:?}, got {:?}",
                c.func, c.args, c.want, got
            ));
        }
    }
    assert!(
        bad.is_empty(),
        "{} of {ran} recorded cases differ:\n{}",
        bad.len(),
        bad.join("\n")
    );
    assert_eq!(
        ran, total,
        "recorded cases whose arguments don't fit the Rust signatures"
    );
    ran
}
