# Port map — lyrics.py → Rust

Goal: standalone `sakura-lyrics` binary replacing lyrics.py (see DECISIONS.md ADR-001..005).

| Unit | State | Result |
|---|---|---|
| lyrics-rs (13 pure functions of lyrics.py) | done 2026-12-01 | `gate` passed; `diff` 487/487 exact (curated inputs only: `record --count 0`, because generated cases with huge sizes made the original build multi-GB strings) |
| app shell `rust/app` (MPRIS over D-Bus, lrclib HTTP, 30 fps loop) | done 2026-12-01 | live side-by-side frame identical to Python; uses `../lyrics-rs/src/port.rs` directly |

Measured (20 s, same song): Python 9.6% CPU incl. playerctl, 22.4 MB peak; Rust 0.9% CPU, 8.1 MB peak.
ADR-006: the app now draws with `view.rs` (smooth glide + looping marquee, 60 fps), so its frames differ from Python on purpose; the port itself still matches.
Cutover: `sakura-music` starts the lyrics through `sakura-run lyrics`: `sakura-lyrics` when installed, else lyrics.py; `SAKURA_PYTHON=lyrics` forces Python (kept as reference, ADR-005).

Cut over 2026-12-08: the lyrics-rs bindings (PyO3) were deleted; `port.rs` and the 487 recorded cases now live in `app/` and run under `cargo test` (see DECISIONS.md).

Out of scope: sakura-music (bash watcher), cava.
