# Glossary

| Term (Python) | Meaning | Rust |
|---|---|---|
| lines | synced lyrics: list of (ms, text), sorted | `Vec<(i64, String)>` |
| idx / cur_idx | index of the line being sung (-1 = before the first) | `i64` |
| prev_idx | the line that was current before idx (fades out) | `i64` |
| disp | eased scroll offset in rows (float), rounded half-to-even when drawn | `f64` |
| block | one lyric line wrapped to the panel width: (first_row, rows) | `(i64, Vec<String>)` |
| marquee | sideways scrolling of a too-long title/artist | `marquee()` |
| frame | one full ANSI screen string | `String` |
