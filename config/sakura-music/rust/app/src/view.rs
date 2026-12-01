//! Smoother drawing for the Rust app (a deliberate change from lyrics.py, which the gated
//! `port::render` still matches exactly):
//! * lyrics glide: a line between two rows is drawn in both, brightness split by how far it
//!   has moved, so the push-up looks continuous instead of jumping a row at a time;
//! * the title/artist marquee loops continuously (`text • text …`) with a rest at the start
//!   of each loop, instead of scrolling to the end and snapping back.

use crate::port::{self, C_ARTIST, C_CUR, C_GLASS, C_NEXT, C_PAST, C_TITLE, EDGE_ROWS, Rgb};
use serde_json::Value;

const MARQUEE_PAUSE: f64 = 2.0; // seconds of rest at the start of every loop
const MARQUEE_SPEED: f64 = 9.0; // characters per second
const MARQUEE_GAP: &str = "   •   ";

fn centre(text: &str, cols: i64) -> String {
    let pad = port::floor_div(cols - port::chars_len(text), 2).max(0);
    " ".repeat(pad as usize) + text
}

/// Seamless looping marquee: text that fits is returned as-is.
pub fn marquee(text: &str, cols: i64, elapsed: f64) -> String {
    let n = port::chars_len(text);
    if n <= cols || cols <= 0 {
        return text.to_owned();
    }
    let looped: Vec<char> = format!("{text}{MARQUEE_GAP}").chars().collect();
    let period_chars = looped.len() as f64;
    let cycle = MARQUEE_PAUSE + period_chars / MARQUEE_SPEED;
    let t = elapsed.rem_euclid(cycle);
    let off = if t < MARQUEE_PAUSE {
        0
    } else {
        ((t - MARQUEE_PAUSE) * MARQUEE_SPEED) as usize % looped.len()
    };
    looped
        .iter()
        .cycle()
        .skip(off)
        .take(cols as usize)
        .collect()
}

#[expect(clippy::too_many_arguments, reason = "same inputs as port::render")]
pub fn render(
    cols: i64,
    rows: i64,
    title: &str,
    artist: &str,
    lines: Option<&[Value]>,
    loading: bool,
    idx: i64,
    prev_idx: i64,
    disp: f64,
    fade_elapsed: f64,
    marquee_elapsed: f64,
) -> Option<String> {
    if rows < 4 || cols < 1 {
        return None;
    }
    let mut screen = vec![String::new(); rows as usize];
    screen[0] = format!(
        "{}\x1b[1m{}\x1b[22m",
        port::fg_rgb(C_TITLE),
        centre(&marquee(&format!("♪ {title}"), cols, marquee_elapsed), cols)
    );
    if !artist.is_empty() {
        screen[1] = port::fg_rgb(C_ARTIST) + &centre(&marquee(artist, cols, marquee_elapsed), cols);
    }
    let top = 3;
    match lines {
        Some(lines) if !lines.is_empty() => {
            let blocks = port::blocks(lines, cols).ok()?;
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
