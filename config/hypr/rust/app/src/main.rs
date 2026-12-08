//! sakura-term — Super+` : pull your terminal over whatever you're doing, press again to put it back.
//! Rust port of `scripts/term-toggle.py` (see ../DECISIONS.md): same steps, same state file,
//! but it talks to Hyprland's socket directly instead of starting `hyprctl` for every call.
//!
//! * First press: the most recently used kitty window (never the one running Claude Code)
//!   comes to the current workspace, maximized on top of everything, and gets focus.
//!   No terminal open? A new one is started.
//! * Second press: the terminal goes back where it came from, and the window you were
//!   using before gets focus again.

mod port;

use serde_json::{Map, Value, json};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;
use std::{env, fs, thread};

const STASH: &str = "special:term"; // hidden workspace for a terminal this program started

fn state_path() -> PathBuf {
    PathBuf::from(env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".into()))
        .join("sakura-term.json")
}

/// One request on Hyprland's command socket (what `hyprctl` sends); "" when it is not reachable.
fn request(cmd: &str) -> String {
    let (Ok(run), Ok(sig)) = (
        env::var("XDG_RUNTIME_DIR"),
        env::var("HYPRLAND_INSTANCE_SIGNATURE"),
    ) else {
        return String::new();
    };
    let Ok(mut sock) = UnixStream::connect(
        PathBuf::from(run)
            .join("hypr")
            .join(sig)
            .join(".socket.sock"),
    ) else {
        return String::new();
    };
    let mut out = String::new();
    if sock.write_all(cmd.as_bytes()).is_ok() {
        let _ = sock.read_to_string(&mut out);
    }
    out
}

/// `hyprctl <what> -j`; Null when the answer is not JSON (like the Python's None).
fn hypr(what: &str) -> Value {
    serde_json::from_str(&request(&format!("j/{what}"))).unwrap_or(Value::Null)
}

fn dispatch(expr: &str) {
    request(&format!("/dispatch {expr}"));
}

fn s(v: Value) -> String {
    v.as_str().unwrap_or_default().to_owned()
}
fn win(addr: &Value) -> String {
    s(port::win(addr.clone()).unwrap_or_default())
}
fn lua_ws(ws: &Value) -> String {
    s(port::lua_ws(ws.clone()).unwrap_or_default())
}
fn ws_of(c: &Value) -> Value {
    port::ws_of(c.clone()).unwrap_or(Value::Null)
}
/// Python's str() of a number from Hyprland's JSON (fullscreen states)
fn num(v: &Value) -> String {
    v.to_string()
}

/// True when Claude Code runs somewhere under this kitty process.
fn runs_claude(pid: i64) -> bool {
    let mut todo = vec![pid];
    while let Some(p) = todo.pop() {
        if fs::read_to_string(format!("/proc/{p}/comm")).is_ok_and(|c| c.trim() == "claude") {
            return true;
        }
        let Ok(tasks) = fs::read_dir(format!("/proc/{p}/task")) else {
            continue;
        };
        for task in tasks.flatten() {
            if let Ok(kids) = fs::read_to_string(task.path().join("children")) {
                todo.extend(
                    kids.split_whitespace()
                        .filter_map(|k| k.parse::<i64>().ok()),
                );
            }
        }
    }
    false
}

fn set_fullscreen(addr: &Value, internal: &Value, client: &Value) {
    dispatch(&format!(
        "hl.dsp.window.fullscreen_state({{ internal = {}, client = {}, {} }})",
        num(internal),
        num(client),
        win(addr)
    ));
}

fn summon(term: &Value, here: &Value) {
    if term["workspace"]["name"] != here["name"] {
        let id = here.get("id").and_then(Value::as_i64).unwrap_or(-1);
        let target = if id > 0 {
            here["id"].clone()
        } else {
            here["name"].clone()
        };
        dispatch(&format!(
            "hl.dsp.window.move({{ workspace = {}, follow = false, {} }})",
            lua_ws(&target),
            win(&term["address"])
        ));
    }
    set_fullscreen(&term["address"], &json!(1), &json!(0)); // 1 = maximized: covers the other windows
    dispatch(&format!("hl.dsp.focus({{ {} }})", win(&term["address"])));
}

fn main() {
    let clients: Map<String, Value> = match hypr("clients") {
        Value::Array(list) => list
            .into_iter()
            .filter_map(|c| Some((c["address"].as_str()?.to_owned(), c)))
            .collect(),
        _ => Map::new(),
    };
    let here = match hypr("activeworkspace") {
        Value::Null => json!({"id": 1, "name": "1"}),
        v => v,
    };
    let active = hypr("activewindow");
    let path = state_path();
    let state: Option<Value> = fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .filter(|v| v.as_object().is_some_and(|m| !m.is_empty()));

    if let Some(st) = &state
        && let Some(term) = st["addr"].as_str().and_then(|a| clients.get(a))
    {
        if term["workspace"]["name"] != here["name"] {
            summon(term, &here); // you moved on: bring it here again
            return;
        }
        // put it back
        set_fullscreen(&term["address"], &st["fs"], &st["fsc"]);
        if st["ws"] != ws_of(term) {
            dispatch(&format!(
                "hl.dsp.window.move({{ workspace = {}, follow = false, {} }})",
                lua_ws(&st["ws"]),
                win(&term["address"])
            ));
        }
        let prev = st
            .get("prev")
            .and_then(Value::as_str)
            .and_then(|a| clients.get(a));
        if let Some(prev) = prev.filter(|p| p["address"] != term["address"]) {
            dispatch(&format!("hl.dsp.focus({{ {} }})", win(&prev["address"])));
            if prev["fullscreen"] != st["prev_fs"] {
                set_fullscreen(&prev["address"], &st["prev_fs"], &st["prev_fsc"]);
            }
        }
        let _ = fs::remove_file(&path);
        return;
    }

    // pick a terminal: most recently used kitty that isn't running Claude Code
    let mut terms: Vec<&Value> = clients
        .values()
        .filter(|c| {
            c["class"] == "kitty"
                && c.get("mapped").and_then(Value::as_bool).unwrap_or(true)
                && !runs_claude(c["pid"].as_i64().unwrap_or(-1))
        })
        .collect();
    terms.sort_by_key(|c| c["focusHistoryID"].as_i64().unwrap_or(i64::MAX));
    let (term, mut st) = if let Some(term) = terms.first().map(|t| (*t).clone()) {
        let st = json!({"addr": term["address"], "ws": ws_of(&term), "fs": term["fullscreen"], "fsc": term["fullscreenClient"]});
        (term, st)
    } else {
        dispatch("hl.dsp.exec_cmd(\"kitty\")");
        let mut found = None;
        for _ in 0..60 {
            // wait up to 3 s for the window
            thread::sleep(Duration::from_millis(50));
            if let Value::Array(list) = hypr("clients") {
                found = list.into_iter().find(|c| {
                    c["class"] == "kitty"
                        && c["address"]
                            .as_str()
                            .is_some_and(|a| !clients.contains_key(a))
                });
            }
            if found.is_some() {
                break;
            }
        }
        let Some(term) = found else { return };
        let st = json!({"addr": term["address"], "ws": STASH, "fs": 0, "fsc": 0});
        (term, st)
    };

    let prev = active
        .get("address")
        .and_then(Value::as_str)
        .and_then(|a| clients.get(a));
    st["prev"] = prev.map_or(Value::Null, |p| p["address"].clone());
    st["prev_fs"] = prev.map_or(json!(0), |p| p["fullscreen"].clone());
    st["prev_fsc"] = prev.map_or(json!(0), |p| p["fullscreenClient"].clone());
    summon(&term, &here);
    let _ = fs::write(&path, st.to_string());
}

/// The cases rust-anything recorded from the Python original, replayed against `port.rs`
/// (port-report/REPORT.md has the result of the port).
#[cfg(test)]
#[path = "../../../../../rust/port_cases.rs"]
mod port_cases;
#[cfg(test)]
mod recorded {
    use super::port;
    use super::port_cases::*;

    #[test]
    fn match_the_python() {
        replay(include_str!("../port-cases.jsonl"), |f, a| {
            let v = a.first()?.clone();
            Some(match f {
                "win" => port::win(v),
                "lua_ws" => port::lua_ws(v),
                "ws_of" => port::ws_of(v),
                _ => return None,
            })
        });
    }
}
