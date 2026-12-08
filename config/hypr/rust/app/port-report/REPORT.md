## `term-toggle-rs` in Rust

![term-toggle-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `scripts/term-toggle.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 70 / 70 |
| Speedup, call included | 1.4x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 70 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `win` | 16 | 779 ns | 1.4 µs | 1.8x slower |
| `lua_ws` | 24 | 1.6 µs | 985 ns | 1.6x |
| `ws_of` | 30 | 660 ns | 1.8 µs | 2.8x slower |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `hypr` | `scripts/term-toggle.py:20` | I/O, rewritten over the Hyprland socket in the app |
| `dispatch` | `scripts/term-toggle.py:28` | I/O, rewritten over the Hyprland socket |
| `runs_claude` | `scripts/term-toggle.py:41` | reads /proc, rewritten in the app and checked live |
| `set_fullscreen` | `scripts/term-toggle.py:58` | I/O |
| `summon` | `scripts/term-toggle.py:68` | I/O |
| `main` | `scripts/term-toggle.py:76` | script entry point; the Rust app replaces it |

Measured with `rust-anything report` on AMD Ryzen 7 5800H with Radeon Graphics, 16 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
