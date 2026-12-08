//! The Rust port of `scripts/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

/// Signal-bar glyphs, weakest to strongest (same order as `BARS` in wifi-menu.py).
pub const BARS: [&str; 5] = ["󰤯", "󰤟", "󰤢", "󰤥", "󰤨"];

/// Percentage (0–100) and bar glyph for an iwd signal in 1/100 dBm.
///
/// Mirrors Python's `max(0, min(100, x))`: `min`/`max` return their first argument unless the
/// comparison holds, so NaN yields 100 %, and every threshold test fails on NaN (weakest bars).
pub fn signal(signal_100dbm: f64) -> (i64, &'static str) {
    let dbm = signal_100dbm / 100.0;
    let scaled = 2.0 * (dbm + 100.0);
    let capped = if scaled < 100.0 { scaled } else { 100.0 };
    let pct = if capped > 0.0 { capped } else { 0.0 };
    let level = if dbm >= -60.0 {
        4
    } else if dbm >= -67.0 {
        3
    } else if dbm >= -75.0 {
        2
    } else if dbm >= -85.0 {
        1
    } else {
        0
    };
    // `int()` truncates toward zero; pct is always within 0..=100 here.
    (pct.trunc() as i64, BARS[level])
}

/// Port of `strength` (`scripts/wifi-menu.py:79`).
pub fn strength(signal_100dbm: f64) -> Result<serde_json::Value, String> {
    let (pct, icon) = signal(signal_100dbm);
    Ok(serde_json::json!({ "$tuple": [pct, icon] }))
}

#[cfg(test)]
mod tests {
    use super::signal;

    #[test]
    fn thresholds_match_the_bar_steps() {
        assert_eq!(signal(-5000.0), (100, "󰤨"));
        assert_eq!(signal(-6000.0), (80, "󰤨"));
        assert_eq!(signal(-6001.0), (79, "󰤥"));
        assert_eq!(signal(-6700.0), (66, "󰤥"));
        assert_eq!(signal(-7500.0), (50, "󰤢"));
        assert_eq!(signal(-8500.0), (30, "󰤟"));
        assert_eq!(signal(-9000.0), (20, "󰤯"));
    }

    #[test]
    fn python_min_max_quirks() {
        assert_eq!(signal(f64::NAN), (100, "󰤯"));
        assert_eq!(signal(f64::NEG_INFINITY), (0, "󰤯"));
        assert_eq!(signal(f64::INFINITY), (100, "󰤨"));
        assert_eq!(signal(-12000.0), (0, "󰤯"));
    }
}
