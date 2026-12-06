//! The Rust port of `picker.py`'s pure helpers: theme files, the loop, card layout, easing.
//! The carousel app (`../app`) includes this file, so its layout is the one checked here.

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

pub const CARD_W: f64 = 720.0;
pub const CARD_H: f64 = 405.0;
pub const SIDE: f64 = 0.66;
pub const STEP: f64 = CARD_W / 2.0 + 48.0 + CARD_W * SIDE / 2.0;

/// Python's `\s` for text (str.isspace): Unicode whitespace plus the 0x1c-0x1f separators.
fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// Port of `parse_conf` (`picker.py:57`): `^([A-Z_]+)="([^"]*)"` per line, `$HOME` expanded.
pub fn parse_conf(text: String, home: Value) -> Result<Value, String> {
    // Python only touches `home` on a match: anything but text fails there, not before
    let home_str = || {
        home.as_str()
            .ok_or_else(|| "TypeError: replace() argument 2 must be str".to_owned())
    };
    let mut conf = Map::new();
    let mut pos = 0; // a line start; a match may span lines, the next search starts after it
    while pos <= text.len() {
        let rest = &text[pos..];
        let key_len = rest
            .find(|c: char| !(c.is_ascii_uppercase() || c == '_'))
            .unwrap_or(rest.len());
        let value = (key_len > 0)
            .then(|| rest[key_len..].strip_prefix("=\""))
            .flatten()
            .and_then(|v| v.find('"').map(|end| &v[..end]));
        match value {
            Some(value) => {
                conf.insert(
                    rest[..key_len].to_owned(),
                    Value::String(value.replace("$HOME", home_str()?)),
                );
                pos += key_len + 2 + value.len() + 1;
                // re.M: the next match must still start at a line start
                match text[pos..].find('\n') {
                    Some(nl) => pos += nl + 1,
                    None => break,
                }
            }
            None => match rest.find('\n') {
                Some(nl) => pos += nl + 1,
                None => break,
            },
        }
    }
    Ok(Value::Object(conf))
}

/// Port of `parse_colors` (`picker.py:65`): `@define-color\s+(\S+)\s+([^;]+);`, a later one wins.
pub fn parse_colors(css: String) -> Result<Value, String> {
    const KEY: &str = "@define-color";
    let mut colors = Map::new();
    let mut from = 0;
    while let Some(at) = css[from..].find(KEY).map(|i| from + i) {
        match define_at(&css, at + KEY.len()) {
            Some((name, value, end)) => {
                colors.insert(name.to_owned(), Value::String(value.to_owned()));
                from = end;
            }
            None => from = at + 1,
        }
    }
    Ok(Value::Object(colors))
}

/// `\s+(\S+)\s+([^;]+);` from `i`, as the regex backtracks: (name, value, end of match).
fn define_at(css: &str, i: usize) -> Option<(&str, &str, usize)> {
    let skip = |from: usize, keep: fn(char) -> bool| {
        css[from..]
            .find(|c: char| !keep(c))
            .map_or(css.len(), |n| from + n)
    };
    let name_at = skip(i, space);
    let name_end = skip(name_at, |c| !space(c));
    let value_at = skip(name_end, space);
    if name_at == i || name_end == name_at || value_at == name_end {
        return None;
    }
    let semi = value_at + css[value_at..].find(';')?;
    if semi > value_at {
        return Some((&css[name_at..name_end], &css[value_at..semi], semi + 1));
    }
    // no text before ';': `\s+` gives its last character back, if it has more than one
    let last = css[name_end..value_at].chars().next_back()?;
    let spare = value_at - last.len_utf8();
    (spare > name_end).then(|| (&css[name_at..name_end], &css[spare..semi], semi + 1))
}

use crate::pynum::Num;

/// Python's `abs()`: an int stays an int.
fn py_abs(x: Num) -> Num {
    match x {
        Num::Int(i) => i
            .checked_abs()
            .map_or(Num::Float((i as f64).abs()), Num::Int),
        Num::Float(f) => Num::Float(f.abs()),
    }
}

fn min2(a: Num, b: Num) -> Num {
    Num::min(&[a, b]).unwrap_or(a)
}

fn max2(a: Num, b: Num) -> Num {
    Num::max(&[a, b]).unwrap_or(a)
}

/// Port of `wrap` (`picker.py:98`): distance in the loop, in (-n/2, n/2].
pub fn wrap(rel: Num, n: Num) -> Result<Num, String> {
    let half = n.true_div(Num::Int(2))?;
    Ok((rel + half).modulo(n)? - half)
}

/// Port of `card_style` (`picker.py:103`): [x offset, scale, opacity, rim] of a card.
pub fn card_style(rel: Num) -> Result<Vec<Num>, String> {
    let (one, a) = (Num::Int(1), py_abs(rel));
    let scale =
        one - Num::Float(1.0 - SIDE) * min2(a, one) - Num::Float(0.15) * max2(a - one, Num::Int(0));
    let fade = if a <= one {
        one
    } else {
        max2(Num::Float(0.0), one - (a - one).true_div(Num::Float(0.9))?)
    };
    let alpha = (one - Num::Float(0.40) * min2(a, one)) * fade;
    let rim = max2(Num::Float(0.0), one - a * Num::Int(2));
    Ok(vec![rel * Num::Float(STEP), scale, alpha, rim])
}

/// Port of `card_at` (`picker.py:111`): -1, 0 or 1 for the card `dx` right of the centre.
pub fn card_at(dx: Num) -> Result<Value, String> {
    let rel = dx.f() / STEP;
    if rel.is_nan() {
        return Err("ValueError: cannot convert float NaN to integer".into());
    }
    if rel.is_infinite() {
        return Err("OverflowError: cannot convert float infinity to integer".into());
    }
    let r = rel.round_ties_even(); // Python's round(): halves go to the even number
    let half = 0.5 * if r == 0.0 { 1.0 } else { SIDE } * CARD_W / STEP;
    if (rel - r).abs() >= half {
        return Ok(Value::Null);
    }
    #[allow(clippy::cast_possible_truncation)] // checked: within i64
    Ok(if r.abs() < 9.2e18 {
        Value::from(r as i64)
    } else {
        serde_json::json!({ "$int": format!("{r:.0}") }) // Python's int is unbounded
    })
}

/// Port of `ease` (`picker.py:117`): one frame-rate independent ease-out step; lands on `target`
/// itself (an int stays an int).
pub fn ease(pos: Num, target: Num, dt: Num) -> Result<Num, String> {
    let e = (-(dt.f()) * 12.0).exp();
    if e.is_infinite() && dt.f().is_finite() {
        return Err("OverflowError: math range error".into());
    }
    let step = Num::Float(1.0 - e);
    let pos = pos + (target - pos) * step;
    Ok(if py_abs(target - pos) < Num::Float(0.002) {
        target
    } else {
        pos
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn conf_and_colors() {
        let c = parse_conf("A=\"1\"\nA=\"2\"\nB=\"$HOME/x\"\n".into(), json!("/h")).unwrap();
        assert_eq!(c, json!({"A": "2", "B": "/h/x"}));
        let c = parse_colors("@define-color a  ;\n@define-color b #fff;".into()).unwrap();
        assert_eq!(c, json!({"a": " ", "b": "#fff"}));
    }

    #[test]
    fn loop_and_cards() {
        assert_eq!(wrap(Num::Int(5), Num::Int(6)).unwrap().f(), -1.0);
        assert_eq!(card_at(Num::Float(0.0)).unwrap(), json!(0));
        assert_eq!(card_at(Num::Float(STEP)).unwrap(), json!(1));
        assert_eq!(card_at(Num::Float(STEP * 0.6)).unwrap(), json!(null)); // between two cards
        assert!(matches!(
            ease(Num::Float(0.999), Num::Int(1), Num::Float(0.016)).unwrap(),
            Num::Int(1)
        ));
    }
}
