//! Smoother drawing for the Rust app (a deliberate change from lyrics.py, which the gated
//! `port::render` still matches exactly):
//! * lyrics glide: a line between two rows is drawn in both, brightness split by how far it
//!   has moved, so the push-up looks continuous instead of jumping a row at a time;
//! * text is measured in terminal cells (CJK = 2), so Korean/Japanese/Chinese lines centre
//!   and wrap correctly;
//! * no scrolling title: the panel widens to fit it (main.rs), and only a title too long for
//!   the widest panel is cut with "…".

use crate::port::{self, C_ARTIST, C_CUR, C_GLASS, C_NEXT, C_PAST, C_TITLE, EDGE_ROWS, Rgb};
use serde_json::Value;

/// Song title colour: $SAKURA_ACCENT (#rrggbb, the theme's accent, set by sakura-music), else sakura pink.
static TITLE: std::sync::LazyLock<Rgb> = std::sync::LazyLock::new(|| {
    std::env::var("SAKURA_ACCENT")
        .ok()
        .and_then(|h| {
            let h = h.strip_prefix('#')?;
            let c = |i: usize| i64::from_str_radix(h.get(i..i + 2)?, 16).ok();
            Some([c(0)?, c(2)?, c(4)?])
        })
        .unwrap_or(C_TITLE)
});

/// Terminal cells a character takes: 2 for East Asian wide/fullwidth and emoji, 0 for
/// combining marks and zero-width characters, else 1.
fn char_width(c: char) -> i64 {
    match c as u32 {
        0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F | 0x20D0..=0x20FF => 0,
        0x1100..=0x115F
        | 0x2E80..=0x303E
        | 0x3041..=0x33FF
        | 0x3400..=0x4DBF
        | 0x4E00..=0x9FFF
        | 0xA000..=0xA4CF
        | 0xA960..=0xA97F
        | 0xAC00..=0xD7A3
        | 0xF900..=0xFAFF
        | 0xFE30..=0xFE4F
        | 0xFF00..=0xFF60
        | 0xFFE0..=0xFFE6
        | 0x1F300..=0x1F64F
        | 0x1F900..=0x1F9FF
        | 0x20000..=0x3FFFD => 2,
        _ => 1,
    }
}

pub fn width(text: &str) -> i64 {
    text.chars().map(char_width).sum()
}

fn centre(text: &str, cols: i64) -> String {
    let pad = port::floor_div(cols - width(text), 2).max(0);
    " ".repeat(pad as usize) + text
}

/// `text` cut to `cols` cells, ending in "…" when it had to be cut.
pub fn fit(text: &str, cols: i64) -> String {
    if width(text) <= cols {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut w = 0;
    for c in text.chars() {
        if w + char_width(c) > cols - 1 {
            break;
        }
        w += char_width(c);
        out.push(c);
    }
    out.trim_end().to_owned() + "…"
}

/// Word-wrap to `cols` cells; words wider than a line are broken (CJK has no spaces).
fn wrap(text: &str, cols: i64) -> Vec<String> {
    let cols = cols.max(1);
    let mut out: Vec<String> = Vec::new();
    let (mut line, mut w) = (String::new(), 0);
    for word in text.split_whitespace() {
        let ww = width(word);
        if w > 0 && w + 1 + ww <= cols {
            line.push(' ');
            line.push_str(word);
            w += 1 + ww;
            continue;
        }
        if w > 0 {
            out.push(std::mem::take(&mut line));
            w = 0;
        }
        for c in word.chars() {
            let cw = char_width(c);
            if w + cw > cols && w > 0 {
                out.push(std::mem::take(&mut line));
                w = 0;
            }
            line.push(c);
            w += cw;
        }
    }
    if w > 0 || out.is_empty() {
        out.push(line);
    }
    out
}

/// Like `port::blocks` (first row + wrapped rows per line, a blank row between lines),
/// but wrapping by cell width.
/// A lyric line: its first row and its wrapped rows.
pub type Block = (i64, Vec<String>);

pub fn blocks(lines: &[Value], cols: i64) -> Vec<Block> {
    let mut row = 0;
    lines
        .iter()
        .map(|l| {
            let text = l
                .get("$tuple")
                .and_then(|t| t.get(1))
                .and_then(Value::as_str)
                .unwrap_or("");
            let wrapped = wrap(text, cols);
            let b = (row, wrapped);
            row += b.1.len() as i64 + 1;
            b
        })
        .collect()
}

/// Like `port::scroll_target`: the row to scroll to so line `idx` sits a third of the way down.
pub fn scroll_target(blocks: &[(i64, Vec<String>)], idx: i64, rows: i64) -> i64 {
    let anchor = port::floor_div(rows - 3, 3).max(1);
    let first = usize::try_from(idx)
        .ok()
        .and_then(|i| blocks.get(i))
        .map_or(0, |b| b.0);
    first - anchor
}

#[expect(clippy::too_many_arguments, reason = "same inputs as port::render")]
pub fn render(
    cols: i64,
    rows: i64,
    title: &str,
    artist: &str,
    lines: Option<&[(i64, Vec<String>)]>,
    loading: bool,
    idx: i64,
    prev_idx: i64,
    disp: f64,
    fade_elapsed: f64,
) -> Option<String> {
    if rows < 4 || cols < 1 {
        return None;
    }
    let mut screen = vec![String::new(); rows as usize];
    screen[0] = format!(
        "{}\x1b[1m{}\x1b[22m",
        port::fg_rgb(*TITLE),
        centre(&fit(&format!("♪ {title}"), cols), cols)
    );
    if !artist.is_empty() {
        screen[1] = port::fg_rgb(C_ARTIST) + &centre(&fit(artist, cols), cols);
    }
    let top = 3;
    match lines {
        Some(lines) if !lines.is_empty() => {
            let blocks = lines;
            let fade = (fade_elapsed / 0.35).min(1.0);
            let fade = fade * fade * (3.0 - 2.0 * fade);
            // best (weight, text) per screen row: a gliding line covers two rows
            let mut best: Vec<(f64, String)> = vec![(0.0, String::new()); rows as usize];
            for (i, (r0, wrapped)) in blocks.iter().enumerate() {
                let (i, d) = (i as i64, i as i64 - idx);
                let (mut col, bold): (Rgb, bool) = if i == idx {
                    (port::mix_rgb(C_NEXT, C_CUR, fade), true)
                } else if i == prev_idx && fade < 1.0 {
                    (port::mix_rgb(C_CUR, C_PAST, fade), false)
                } else if i < idx {
                    (C_PAST, false)
                } else {
                    (C_NEXT, false)
                };
                if d != 0 {
                    let strength = if d > 0 { 0.85 } else { 0.80 } - 0.17 * (d.abs() - 1) as f64;
                    col = port::mix_rgb(C_GLASS, col, strength.max(0.18));
                }
                for (j, text) in wrapped.iter().enumerate() {
                    let y = (top + r0 + j as i64) as f64 - disp; // fractional row while gliding
                    let y0 = y.floor();
                    for (row, weight) in [(y0 as i64, 1.0 - (y - y0)), (y0 as i64 + 1, y - y0)] {
                        if weight < 0.02 || row < top || row >= rows {
                            continue;
                        }
                        let edge = ((row - top + 1) as f64 / EDGE_ROWS as f64)
                            .min((rows - row) as f64 / EDGE_ROWS as f64)
                            .clamp(0.0, 1.0);
                        let c = port::mix_rgb(C_GLASS, col, edge * weight);
                        let cell = &mut best[row as usize];
                        if weight > cell.0 {
                            *cell = (
                                weight,
                                format!(
                                    "{}{}{}\x1b[22m",
                                    port::fg_rgb(c),
                                    if bold && weight >= 0.5 { "\x1b[1m" } else { "" },
                                    centre(text, cols)
                                ),
                            );
                        }
                    }
                }
            }
            for (row, (w, text)) in best.into_iter().enumerate() {
                if w > 0.0 {
                    screen[row] = text;
                }
            }
        }
        _ => {
            let msg = if loading || lines.is_none() {
                "Loading lyrics…"
            } else {
                "No synced lyrics for this song"
            };
            let at = (top + port::floor_div(rows - top, 3).max(0)) as usize;
            screen[at] = port::fg_rgb(C_ARTIST) + &centre(msg, cols);
        }
    }
    let body: Vec<String> = screen
        .iter()
        .map(|s| format!("\x1b[2K{s}\x1b[0m"))
        .collect();
    Some(format!("\x1b[H{}", body.join("\r\n")))
}
