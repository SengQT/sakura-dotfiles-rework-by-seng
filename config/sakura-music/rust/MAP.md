# Port map — lyrics.py → Rust

Goal: standalone `sakura-lyrics` binary replacing lyrics.py (see DECISIONS.md ADR-001..005).

| Unit | State | Result |
|---|---|---|
| lyrics-rs (13 pure functions of lyrics.py) | done 2026-12-01 | `gate` passed; `diff` 487/487 exact (curated inputs only: `record --count 0`, because generated cases with huge sizes made the original build multi-GB strings) |
| app shell `rust/app` (MPRIS over D-Bus, lrclib HTTP, 30 fps loop) | done 2026-12-01 | live side-by-side frame identical to Python; uses `../lyrics-rs/src/port.rs` directly |

Measured (20 s, same song): Python 9.6% CPU incl. playerctl, 22.4 MB peak; Rust 0.9% CPU, 8.1 MB peak.
ADR-006: the app now draws with `view.rs` (smooth glide + looping marquee, 60 fps), so its frames differ from Python on purpose; the port itself still matches.
Cutover: music.sh runs `sakura-lyrics` when installed; `SAKURA_LYRICS=python` falls back to lyrics.py (kept as reference, ADR-005).

Not done (optional): `rust-anything app lift` — the bindings in lyrics-rs (PyO3) still exist only for record/diff.
Note: `lyrics-rs/src/pyconv.rs` is generated; it was hand-fixed for a Rust 1.100 clippy lint (`as_chunks`) and would need the same fix after `refresh`.

Out of scope: music.sh (bash watcher), cava.
