# Decisions — porting lyrics.py to Rust

## ADR-001: Port the lyrics panel to a standalone Rust binary
Status: accepted (2026-12-01)
Context: lyrics.py runs for as long as music plays (30 fps redraw). Measured: ~15 MB private RAM, ~2.6% CPU, plus ~5 playerctl processes spawned per second.
Decision: A pure Rust binary (`sakura-lyrics`) replaces `python3 -u lyrics.py` in music.sh. The pure functions are ported through the `lyrics-rs` unit (end state: scaffold — its PyO3 bindings exist only to record and diff, and are dropped at the lift).
Consequences: The Rust binary must be built with cargo; install.sh does that.

## ADR-002: Read the player over D-Bus (MPRIS), not playerctl
Status: accepted (2026-12-01)
Context: poll() spawns `playerctl -a metadata` every 0.2 s.
Decision: The Rust shell reads org.mpris.MediaPlayer2.* players directly over the session bus (zbus, blocking). Same rule as before: the first player whose PlaybackStatus is "Playing"; fields artist (first of xesam:artist), title, mpris:length (µs), Position (µs).
Consequences: No playerctl processes. Player order follows the bus name list (sorted), which may differ from playerctl's order when two players play at once.

## ADR-003: Same lyrics source, cache and request shape
Status: accepted (2026-12-01)
Decision: lrclib.net /api/get then /api/search, User-Agent `sakura-lyrics/1.0`, 6 s timeout, cache in ~/.cache/sakura-lyrics/<sha1(artist\ntitle\nlength)>.lrc (same file names, so the existing cache is reused). HTTP via ureq (blocking, rustls).

## ADR-004: Equivalence bar
Status: accepted (2026-12-01)
Decision: Everything that decides what is drawn (parse_lrc, clean_title, candidates, centre, marquee, blocks_for, current_index, scroll_target, ease, mix/fg/rgb, render) matches the Python byte-for-byte on the recorded cases (`diff` N/N, `gate` passes). The I/O shell (player, HTTP, terminal loop) is rewritten and checked by running it live side by side.

## ADR-005: Cutover only on measured gain
Status: accepted (2026-12-01)
Decision: music.sh switches to the Rust binary only if it measures lower RAM and CPU than the Python. lyrics.py stays in the repo as reference until the user says to delete it.

## ADR-006: Smoother drawing in the Rust app only
Status: accepted (2026-12-01)
Context: The user asked for a smoother lyrics push-up and title scroll. A terminal moves text in whole rows/characters.
Decision: `rust/app/src/view.rs` draws at 60 fps with time-based easing; a line between two rows is drawn in both with its brightness split by distance (glide), and the marquee loops seamlessly (`text • text`) with a 2 s rest per loop. The gated `port::render` is unchanged and still matches lyrics.py (487/487); lyrics.py (the fallback) keeps the old look.
Consequences: The app's frames intentionally differ from Python's while animating; ~2% CPU at 60 fps (Python: ~9.6%).
