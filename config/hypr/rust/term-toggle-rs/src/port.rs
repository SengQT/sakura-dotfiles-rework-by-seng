//! The Rust port of `scripts/term-toggle.py`'s pure helpers (`win`, `lua_ws`, `ws_of`).
//!
//! The values are JSON (what Hyprland sends), so Python's `str()`, `repr()` and `json.dumps()`
//! are reproduced here for JSON values: the Lua dispatch strings must be byte-identical.

#![forbid(unsafe_code)]

use serde_json::{Map, Number, Value};

/// Port of `win` (`scripts/term-toggle.py:32`): `f'window = "address:{addr}"'`.
pub fn win(addr: serde_json::Value) -> Result<serde_json::Value, String> {
    // recorded-literal: the f-string template of term-toggle.py:33
    Ok(Value::String(format!(
        "window = \"address:{}\"",
        py_str(&addr)
    )))
}

/// Port of `lua_ws` (`scripts/term-toggle.py:36`): a number as it is, anything else as JSON.
pub fn lua_ws(ws: serde_json::Value) -> Result<serde_json::Value, String> {
    // isinstance(ws, int) is also true for bool (str(True) == "True")
    let out = match &ws {
        Value::Bool(_) => py_str(&ws),
        Value::Number(n) if n.is_i64() || n.is_u64() => n.to_string(),
        _ => json_dumps(&ws),
    };
    Ok(Value::String(out))
}

/// Port of `ws_of` (`scripts/term-toggle.py:62`): a window's workspace number, or its name.
pub fn ws_of(c: serde_json::Value) -> Result<serde_json::Value, String> {
    let w = subscript(&c, "workspace")?;
    let Value::Object(map) = w else {
        return Err(format!(
            "AttributeError: '{}' object has no attribute 'get'",
            py_type(w)
        ));
    };
    let special = map.get("type") == Some(&Value::String("special".into()));
    if !special {
        let id = map.get("id").cloned().unwrap_or(Value::from(-1));
        if greater_than_zero(&id)? {
            return Ok(id);
        }
    }
    subscript(w, "name").cloned()
}

/// `value[key]` with Python's errors: KeyError on a dict, TypeError on anything else.
fn subscript<'a>(value: &'a Value, key: &str) -> Result<&'a Value, String> {
    match value {
        Value::Object(map) => map
            .get(key)
            .ok_or_else(|| format!("KeyError: {}", py_repr(&Value::from(key)))),
        Value::String(_) => Err("TypeError: string indices must be integers, not 'str'".into()),
        Value::Array(_) => {
            Err("TypeError: list indices must be integers or slices, not str".into())
        }
        other => Err(format!(
            "TypeError: '{}' object is not subscriptable",
            py_type(other)
        )),
    }
}

/// `value > 0` in Python: numbers and bools compare, everything else is a TypeError.
fn greater_than_zero(value: &Value) -> Result<bool, String> {
    match value {
        Value::Bool(b) => Ok(*b),
        Value::Number(n) => Ok(n.as_f64().is_some_and(|f| f > 0.0)),
        other => Err(format!(
            "TypeError: '>' not supported between instances of '{}' and 'int'",
            py_type(other)
        )),
    }
}

fn py_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "NoneType",
        Value::Bool(_) => "bool",
        Value::Number(n) if n.is_f64() => "float",
        Value::Number(_) => "int",
        Value::String(_) => "str",
        Value::Array(_) => "list",
        Value::Object(_) => "dict",
    }
}

/// Python's `str()`: strings as they are, everything else as `repr()`.
fn py_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => py_repr(other),
    }
}

/// Python's `repr()` of a JSON value.
fn py_repr(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Number(n) => py_number(n),
        Value::String(s) => py_repr_str(s),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => py_dict(map, py_repr_str, py_repr, ": "),
    }
}

/// Python's `json.dumps()` with its defaults (", " and ": " separators, ensure_ascii).
fn json_dumps(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => py_number(n),
        Value::String(s) => json_str(s),
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(json_dumps).collect::<Vec<_>>().join(", ")
        ),
        Value::Object(map) => py_dict(map, json_str, json_dumps, ": "),
    }
}

fn py_dict(
    map: &Map<String, Value>,
    key: fn(&str) -> String,
    val: fn(&Value) -> String,
    sep: &str,
) -> String {
    let parts: Vec<String> = map
        .iter()
        .map(|(k, v)| format!("{}{sep}{}", key(k), val(v)))
        .collect();
    format!("{{{}}}", parts.join(", "))
}

/// An int as it is; a float as Python's `repr(float)` (shortest round-trip digits,
/// scientific notation below 1e-4 and from 1e16 up, always a `.0` or an exponent).
fn py_number(n: &Number) -> String {
    let Some(f) = n.as_f64().filter(|_| n.is_f64()) else {
        return n.to_string();
    };
    if f.is_nan() {
        return "NaN".into();
    }
    if f.is_infinite() {
        return if f > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    let sci = format!("{f:e}"); // shortest digits, e.g. "1.5e-5", "1e21", "-2.5e0"
    let (mantissa, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    if (-4..16).contains(&exp) {
        let s = format!("{f}");
        if s.contains('.') { s } else { format!("{s}.0") }
    } else {
        let sign = if exp < 0 { '-' } else { '+' };
        format!("{mantissa}e{sign}{:02}", exp.abs())
    }
}

/// Python's `repr(str)`: single quotes unless the text has ' and no ".
fn py_repr_str(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::with_capacity(s.len() + 2);
    out.push(quote);
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// A JSON string with Python's ensure_ascii: everything past ASCII as \uXXXX (surrogate pairs).
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04x}"));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lua_ws_numbers_and_names() {
        assert_eq!(lua_ws(json!(3)).unwrap(), json!("3"));
        assert_eq!(lua_ws(json!(true)).unwrap(), json!("True"));
        assert_eq!(
            lua_ws(json!("special:term")).unwrap(),
            json!("\"special:term\"")
        );
        assert_eq!(
            lua_ws(json!("日🌸")).unwrap(),
            json!("\"\\u65e5\\ud83c\\udf38\"")
        );
        assert_eq!(
            lua_ws(json!({"a": [1, 0.5]})).unwrap(),
            json!("{\"a\": [1, 0.5]}")
        );
    }

    #[test]
    fn win_uses_python_str() {
        assert_eq!(
            win(json!("0x1")).unwrap(),
            json!("window = \"address:0x1\"")
        );
        assert_eq!(
            win(json!(null)).unwrap(),
            json!("window = \"address:None\"")
        );
        assert_eq!(
            win(json!({"a": "it's"})).unwrap(),
            json!("window = \"address:{'a': \"it's\"}\"")
        );
    }

    #[test]
    fn floats_like_python() {
        assert_eq!(py_number(&Number::from_f64(1e21).unwrap()), "1e+21");
        assert_eq!(py_number(&Number::from_f64(0.1).unwrap()), "0.1");
        assert_eq!(py_number(&Number::from_f64(5.0).unwrap()), "5.0");
        assert_eq!(py_number(&Number::from_f64(1.5e-5).unwrap()), "1.5e-05");
    }

    #[test]
    fn ws_of_rules() {
        assert_eq!(
            ws_of(json!({"workspace": {"id": 4, "name": "4"}})).unwrap(),
            json!(4)
        );
        assert_eq!(
            ws_of(json!({"workspace": {"id": -98, "name": "special:term", "type": "special"}}))
                .unwrap(),
            json!("special:term")
        );
        assert!(
            ws_of(json!({"workspace": {"id": -1}}))
                .unwrap_err()
                .starts_with("KeyError")
        );
        assert!(
            ws_of(json!({"workspace": "x"}))
                .unwrap_err()
                .starts_with("AttributeError")
        );
        assert!(
            ws_of(json!({"workspace": {"id": "a"}}))
                .unwrap_err()
                .starts_with("TypeError")
        );
    }
}
