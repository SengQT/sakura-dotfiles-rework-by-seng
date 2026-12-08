## `scripts-rs` in Rust

![scripts-rs report card](card.svg)

| | |
| --- | --- |
| Unit | `scripts/` (Python) |
| Comparison | exact |
| Recorded cases matched | 41 / 41 |
| Speedup, call included | 1.2x slower (geometric mean) |
| Fallback to the original | 0.0% (0 of 41 recorded cases) |
| Switched on | off |
| End state | scaffold: delete the bindings at cut-over |

| Function | Cases | Original per call | Rust per call | Speedup |
| --- | ---: | ---: | ---: | ---: |
| `strength` | 41 | 587 ns | 676 ns | 1.2x slower |

### Kept in Python

| Export | Where | Reason |
| --- | --- | --- |
| `main` | `scripts/wifi-menu.py:456` | a command-line entry point: it stays in Python, and 'app front-door' takes the command line over when the whole app moves |
| `Agent` | `scripts/wifi-menu.py:86` | class: '@dbus.service.method' method 'Cancel', '@dbus.service.method' method 'Release', '@dbus.service.method' method 'RequestPassphrase', inherits from dbus.service.Object, public attribute 'pending' |
| `WifiMenu` | `scripts/wifi-menu.py:109` | class: inherits from Gtk.Window, public attribute 'agent', public attribute 'bus', public attribute 'busy', public attribute 'dev_path', public attribute 'dirty', public attribute 'expanded' |

Measured with `rust-anything report` on AMD Ryzen 7 5800H with Radeon Graphics, 16 cores, Linux: `diff` replays every recorded case, `bench` times them on both sides as callers call them. Reproduce: `rust-anything diff` and `rust-anything bench` in the crate folder.
