# Decisions — porting wifi-menu.py to Rust

## ADR-001: A standalone Rust binary, Python kept as fallback
Status: accepted (2026-12-03)
Context: The user asked to see the Wi-Fi flyout in Rust. It is a GTK window plus live iwd D-Bus calls.
Decision: `sakura-wifi` (`app/`) is what the bar runs when it is installed; otherwise the bar runs `scripts/wifi-menu.py`. `install.sh wifi` builds and installs it. wifi-menu.py stays in the repo until the user says to delete it.
Consequences: The Python dependencies (python-gobject, gtk-layer-shell, python-dbus) stay in packages.txt for the fallback.

## ADR-002: GTK4, not GTK3
Status: accepted (2026-12-03)
Context: The Rust GTK3 bindings (gtk 0.18, gtk-layer-shell 0.8) are archived; gtk4-rs and gtk4-layer-shell are maintained and installed.
Decision: GTK4 + gtk4-layer-shell, D-Bus through zbus (blocking), as in sakura-lyrics. The CSS is the Python's palette with literal colours (GTK 4.16 deprecated `@define-color`).
Consequences: Widgets differ slightly: the password box is a GtkPasswordEntry with its own peek icon.

## ADR-003: Ask for blur in CSS (`backdrop-filter`)
Status: accepted (2026-12-03)
Context: GTK 4.24 binds `ext_background_effect_v1` for every window and sends an empty blur region unless CSS asks for one. Hyprland follows the client's region over the `blur-wifi-menu` layer rule, so the panel showed no blur (seen in screenshots, confirmed with WAYLAND_DEBUG).
Decision: `#panel { backdrop-filter: blur(12px); }`. GTK then sends `set_blur_region` with the panel's rounded shape.
Consequences: The layer rule in hyprland.lua still serves the Python fallback.

## ADR-004: Equivalence bar
Status: accepted (2026-12-03)
Decision: `strength` (signal → percent and bar glyph) is ported through the `scripts-rs` unit (end state: scaffold) and matches the Python on every recorded case (`diff` 41/41, `gate` passes, exact). It keeps Python's `min`/`max` behaviour on NaN. The app calls it as `port::signal`. Everything else (window, list, connect/password agent, power, forget, pid-file toggle) is a rewrite of the same logic, checked by running both side by side.
Consequences: `toggle_existing` was left out of the bridge: it reads a pid file and signals a process, so a recording would only capture the machine's state at that moment.

## ADR-005: Measured result
Status: recorded (2026-12-03)
Context: Unlike the lyrics panel, this runs only while the flyout is open.
Measured: time to map ~225 ms for both; private memory 27.5 MB (Rust) vs 27.6 MB (Python). Startup is dominated by GTK, D-Bus and the compositor.
Consequences: The gain is no Python runtime and a maintained toolkit, not speed or memory.

## ADR-006: Colours from the current theme
Status: accepted (2026-12-08), supersedes the "literal colours" part of ADR-002
Context: Themes arrived after ADR-002; with literals the flyout stayed Pixel Sakura in every theme.
Decision: The CSS uses the theme's colour names (@mist, @slate, @sakura, ...) and `palette()` loads `sakura-themes/current/colors.css` in front of it, as wifi-menu.py does. GTK 4 still parses `@define-color` (checked against all six themes, no parsing errors).
Consequences: If a later GTK drops `@define-color`, every GTK surface of the rice (bar, clocks, dock, Files, this flyout) needs the same change at once.

## ADR-007: Cut-over, scaffold deleted
Status: done (2026-12-08)
The PyO3 scaffold crate was deleted, as its end state said. Before that it was
re-recorded from the current Python (41 cases, identical to the first recording) and `diff` matched
exactly; the result is in `app/port-report/REPORT.md`. `port.rs` now lives in `app/src/`, and the
recording in `app/port-cases.jsonl` is replayed by `cargo test` (rust/port_cases.rs at the repo root).
To compare with the Python again: `rust-anything bridge` the unit anew and copy `app/src/port.rs` in.
