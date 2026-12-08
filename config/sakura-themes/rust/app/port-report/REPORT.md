## `picker-rs` in Rust

![picker-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `picker.py` (Python) |
| Comparison | exact |
| Recorded cases matched | 180 / 180 |
| Speedup, call included | 1.6x (geometric mean) |
| Fallback to the original | 0.0% (0 of 180 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `parse_conf` | 13 | 5.4 µs | 2.3 µs | 2.4x |
| `parse_colors` | 11 | 7.8 µs | 7.4 µs | 1.1x |
| `card_style` | 30 | 1.1 µs | 453 ns | 2.5x |
| `card_at` | 66 | 536 ns | 262 ns | 2.0x |
| `wrap` | 36 | 297 ns | 325 ns | 1.1x slower |
| `ease` | 24 | 495 ns | 332 ns | 1.5x |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `rounded` | `picker.py:70` | GTK object |
| `rgba` | `picker.py:77` | GTK object |
| `load_themes` | `picker.py:83` | reads the theme folders; rewritten in the app |
| `Carousel` | `picker.py:123` | class: GTK widget; rewritten in the app |
| `Picker` | `picker.py:196` | class: GTK app; rewritten in the app |

Measured with `rust-anything report` on AMD Ryzen 7 5800H with Radeon Graphics, 16 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
