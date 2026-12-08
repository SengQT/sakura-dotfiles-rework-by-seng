# Decisions — porting term-toggle.py to Rust

## ADR-001: A standalone Rust binary, Python kept as fallback
Status: accepted (2026-12-06)
Context: Super+` ran `term-toggle.py`: Python start-up plus one `hyprctl` process per query and per dispatch (5–8 per press).
Decision: `sakura-term` (`app/`) is what Super+` runs when it is installed; otherwise `scripts/term-toggle.py`. `install.sh term` builds and installs it. The state file (`$XDG_RUNTIME_DIR/sakura-term.json`) has the same keys, so either one can undo the other's press.

## ADR-002: Talk to Hyprland's socket, not hyprctl
Status: accepted (2026-12-06)
Decision: requests go straight to `$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket.sock`, in hyprctl's format (`j/clients`, `/dispatch <lua>`). No other process is started (except kitty when no terminal is open).

## ADR-003: Equivalence bar
Status: accepted (2026-12-06)
Decision: the helpers that build the Lua commands (`win`, `lua_ws`, `ws_of`: Python's `str()`, `json.dumps()` and its KeyError/TypeError rules) are ported through the `term-toggle-rs` unit (end state: scaffold) and match the Python on all 70 recorded cases (`diff` 70/70, `gate` passes, exact; errors compared by class). The app calls them as `port::*`. The rest (socket I/O, /proc walk, state file) is a rewrite, checked live: for both presses, on the terminal's own workspace and from another one, the Rust sends byte-identical dispatch commands and leaves identical window state and state file.

## ADR-004: Measured result
Status: recorded (2026-12-06)
Measured over 20 presses: 49 ms → 2 ms per press; peak memory 15.0 MB → 2.5 MB.

## ADR-005: Cut-over, scaffold deleted
Status: done (2026-12-08)
The PyO3 scaffold crate was deleted, as its end state said. Before that it was
its recording was still current (70 cases) and `diff` matched
exactly; the result is in `app/port-report/REPORT.md`. `port.rs` now lives in `app/src/`, and the
recording in `app/port-cases.jsonl` is replayed by `cargo test` (rust/port_cases.rs at the repo root).
To compare with the Python again: `rust-anything bridge` the unit anew and copy `app/src/port.rs` in.
