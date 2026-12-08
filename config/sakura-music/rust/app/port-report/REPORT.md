## `lyrics-rs` in Rust

![lyrics-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `lyrics.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 487 / 487 |
| Speedup, call included | 1.0x (geometric mean) |
| Fallback to the original | 0.0% (0 of 487 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `rgb` | 5 | 1.4 µs | 1.5 µs | 1.1x slower |
| `fg` | 4 | 673 ns | 1.1 µs | 1.6x slower |
| `mix` | 8 | 1.5 µs | 1.5 µs | 1.0x slower |
| `centre` | 64 | 347 ns | 577 ns | 1.7x slower |
| `marquee` | 197 | 540 ns | 697 ns | 1.3x slower |
| `parse_lrc` | 18 | 6.0 µs | 3.8 µs | 1.6x |
| `clean_title` | 42 | 7.7 µs | 5.5 µs | 1.4x |
| `candidates` | 31 | 9.6 µs | 10.1 µs | 1.0x slower |
| `blocks_for` | 30 | 85.1 µs | 68.3 µs | 1.2x |
| `current_index` | 9 | 617 ns | 2.4 µs | 3.9x slower |
| `scroll_target` | 30 | 72.0 µs | 59.9 µs | 1.2x |
| `ease` | 8 | 373 ns | 295 ns | 1.3x |
| `render` | 41 | 106.7 µs | 18.6 µs | 5.7x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `http_json` | `lyrics.py:55` | network I/O, rewritten in the Rust app shell (ADR-003) |
| `fetch_lyrics` | `lyrics.py:86` | network + cache I/O, rewritten in the Rust app shell (ADR-003) |
| `load` | `lyrics.py:130` | thread + shared state, rewritten in the Rust app shell |
| `poll` | `lyrics.py:137` | spawns playerctl, replaced by MPRIS over D-Bus (ADR-002) |
| `main` | `lyrics.py:233` | terminal loop, rewritten in the Rust app shell |

Measured with `rust-anything report` on AMD Ryzen 7 5800H with Radeon Graphics, 16 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
