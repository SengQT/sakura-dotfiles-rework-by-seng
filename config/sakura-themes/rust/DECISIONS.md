# Theme carousel in Rust: decisions

1. **Why port it.** Super+T took ~0.30 s to show the carousel; ~0.13 s of that was Python and
   PyGObject starting. The Rust binary (`app/`, `sakura-theme-picker`) shows it in ~0.18 s,
   measured from the key binding to the layer appearing, 4 runs each.
2. **What is checked.** The layout and file logic (`parse_conf`, `parse_colors`, `wrap`,
   `card_style`, `card_at`, `ease`) were pulled out of `picker.py` into pure functions and ported
   in `picker-rs/src/port.rs`; 180 recorded cases (the real theme files plus edge cases) match the
   Python exactly. The app includes that file, so its drawing uses the checked maths. Cases are
   recorded with float numbers only: Python keeps `5` an int where Rust has `5.0`, and the app
   only ever passes floats.
3. **What is not checked by cases.** The GTK window itself (drawing, keys, clicks). Checked by
   hand: a screenshot matches the Python carousel to 0.1 % RMSE, and real key presses (sent with
   Hyprland's `send_shortcut`) give the same steps; Esc, Super+T twice, A and Enter work, and the
   dock restarted by Enter has no `LD_PRELOAD`.
4. **No preload trick.** The binary links gtk4-layer-shell itself, so it needs no `LD_PRELOAD`
   re-exec; it still strips `LD_PRELOAD` from `sakura-theme` in case its caller had one.
5. **Memory** while open is the same as Python (~255 MB, mostly the graphics driver and the six
   wallpaper textures); both exit when closed.
6. **Fallback.** Super+T and `sakura-theme` with no argument run the binary when it is on PATH,
   else `picker.py`, which stays the reference.
7. **Cut-over.** The PyO3 scaffold crate was deleted, as its end state said. Before that it was
   its recording was still current (180 cases) and `diff` matched
   exactly; the result is in `app/port-report/REPORT.md`. `port.rs` now lives in `app/src/`, and the
   recording in `app/port-cases.jsonl` is replayed by `cargo test` (rust/port_cases.rs at the repo root).
   To compare with the Python again: `rust-anything bridge` the unit anew and copy `app/src/port.rs` in.
