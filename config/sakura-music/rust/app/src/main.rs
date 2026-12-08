//! `sakura-lyrics`: the Rust replacement for lyrics.py (see ../DECISIONS.md).
//!
//! The drawing and parsing are the gated port in `port.rs` (487/487 recorded
//! cases match the Python). This file is the I/O shell: the player over D-Bus (MPRIS), lyrics
//! from lrclib.net with the same cache files, and the terminal loop.

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "some port functions are only called by the recorded-case tests"
    )
)]
mod port;
mod view;

use serde_json::Value;
use std::collections::HashMap;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use zbus::zvariant::OwnedValue;

const UA: &str = "sakura-lyrics/1.0";
/// Frame rate: $SAKURA_LYRICS_FPS (sakura-music sets the monitor refresh rate), 60 if unset, max 240.
fn fps() -> u64 {
    std::env::var("SAKURA_LYRICS_FPS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(60, |f| f.round() as u64)
        .clamp(1, 240)
}
/// Push-up easing time constant (seconds): smaller = snappier.
const EASE_TAU: f64 = 0.10;
/// Show a line this many ms before its timestamp (as lyrics.py does).
const LEAD_MS: i64 = 250;
/// A reported position this far (ms) behind our clock is a real jump (seek/stall), not a stale sample.
const RESYNC_MS: i64 = 500;
/// How long a sync-nudge message replaces the artist line (seconds).
const NOTE_SECS: f64 = 2.5;

#[derive(Default)]
struct State {
    artist: String,
    title: String,
    pos_ms: i64,
    pos_at: Option<Instant>,
    rate: f64,
    playing: bool,
    key: Option<(String, String)>,
    lines: Option<Arc<Vec<Value>>>, // None = not loaded yet
    loading: bool,
    /// Per-track manual sync (ms, + = lyrics sooner), from `sakura-music nudge`; saved next to the cache.
    offset_ms: i64,
    offset_path: Option<std::path::PathBuf>,
    note: Option<(String, Instant)>,
}
type Shared = Arc<Mutex<State>>;

// ------------------------------------------------------------------ lyrics (lrclib.net)
fn cache_dir() -> std::path::PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    std::path::Path::new(&home).join(".cache/sakura-lyrics")
}

fn cache_key(artist: &str, title: &str, length_s: i64) -> String {
    sha1_smol::Sha1::from(format!("{artist}\n{title}\n{length_s}"))
        .digest()
        .to_string()
}

/// Lowercase letters/digits only, for comparing track names.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// `Some(lines)` (empty = no synced lyrics) or `None` on a network error (not cached).
fn fetch_lyrics(artist: &str, title: &str, length_s: i64) -> Option<Vec<Value>> {
    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("{}.lrc", cache_key(artist, title, length_s)));
    if let Ok(text) = std::fs::read_to_string(&path) {
        return port::parse_lrc(text).ok();
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(6))
        .user_agent(UA)
        .build();
    let mut lrc = String::new();
    let mut net_ok = false;
    let (pairs, query) = match port::candidates(artist.to_owned(), title.to_owned()) {
        Ok(Value::Object(o)) => {
            let t = o
                .get("$tuple")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let pairs: Vec<(String, String)> = t
                .first()
                .and_then(Value::as_array)
                .map(|ps| {
                    ps.iter()
                        .filter_map(|p| {
                            let p = p.get("$tuple")?.as_array()?;
                            Some((
                                p.first()?.as_str()?.to_owned(),
                                p.get(1)?.as_str()?.to_owned(),
                            ))
                        })
                        .collect()
                })
                .unwrap_or_default();
            (
                pairs,
                t.get(1).and_then(Value::as_str).unwrap_or(title).to_owned(),
            )
        }
        _ => (
            vec![(artist.to_owned(), title.to_owned())],
            title.to_owned(),
        ),
    };
    // YouTube-style "Artist - Song" titles: ask for (Artist, Song) first. Asking for the whole
    // "Artist - Song" as a track name matches fan uploads synced to some other video (seconds off).
    let mut pairs = pairs;
    let na = norm(artist);
    let split_off =
        |(a, t): &(String, String)| norm(a) == na && !na.is_empty() && !t.contains(" - ");
    pairs.sort_by_key(|p| !split_off(p));
    let song = pairs
        .first()
        .filter(|p| split_off(p))
        .map_or_else(|| query.clone(), |p| p.1.clone());
    for (a, t) in &pairs {
        let mut req = agent
            .get("https://lrclib.net/api/get")
            .query("artist_name", a)
            .query("track_name", t);
        if length_s != 0 {
            req = req.query("duration", &length_s.to_string());
        }
        match req.call() {
            Ok(resp) => {
                net_ok = true;
                if let Ok(v) = resp.into_json::<Value>() {
                    lrc = v
                        .get("syncedLyrics")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                }
            }
            Err(ureq::Error::Status(..)) => net_ok = true, // 404 = not found; the network works
            Err(_) => {}
        }
        if !lrc.is_empty() {
            break;
        }
    }
    if lrc.is_empty()
        && let Ok(resp) = agent
            .get("https://lrclib.net/api/search")
            .query("q", &query)
            .call()
    {
        {
            net_ok = true;
            if let Ok(Value::Array(res)) = resp.into_json::<Value>() {
                let mut synced: Vec<&Value> = res
                    .iter()
                    .filter(|r| {
                        r.get("syncedLyrics")
                            .and_then(Value::as_str)
                            .is_some_and(|s| !s.is_empty())
                    })
                    .collect();
                let dur = |r: &Value| r.get("duration").and_then(Value::as_f64).unwrap_or(0.0);
                // same length: prefer the entry named like the song by this artist
                let named = |r: &Value| {
                    let f = |k: &str| norm(r.get(k).and_then(Value::as_str).unwrap_or(""));
                    !(f("trackName") == norm(&song) && (na.is_empty() || f("artistName") == na))
                };
                synced.sort_by(|a, b| {
                    let d = |r: &Value| {
                        if length_s == 0 {
                            0.0
                        } else {
                            (dur(r) - length_s as f64).abs().round()
                        }
                    };
                    d(a).total_cmp(&d(b)).then(named(a).cmp(&named(b)))
                });
                if let Some(best) = synced.first()
                    && (length_s == 0 || (dur(best) - length_s as f64).abs() <= 15.0)
                {
                    lrc = best["syncedLyrics"].as_str().unwrap_or("").to_owned();
                }
            }
        }
    }
    if !net_ok {
        return None;
    }
    let _ = std::fs::write(&path, &lrc);
    port::parse_lrc(lrc).ok()
}

// ------------------------------------------------------------------ player (MPRIS over D-Bus)
struct Track {
    artist: String,
    title: String,
    length_us: i64,
    position_us: i64,
    /// When Position was read (the poll itself can take a while).
    read_at: Instant,
    rate: f64,
}

fn as_string(v: &OwnedValue) -> Option<String> {
    String::try_from(v.try_clone().ok()?).ok()
}
fn as_int(v: &OwnedValue) -> Option<i64> {
    let v = v.try_clone().ok()?;
    i64::try_from(v.try_clone().ok()?)
        .ok()
        .or_else(|| u64::try_from(v.try_clone().ok()?).ok().map(|u| u as i64))
        .or_else(|| i32::try_from(v.try_clone().ok()?).ok().map(i64::from))
        .or_else(|| f64::try_from(v).ok().map(|f| f as i64))
}
/// playerctl prints string lists (xesam:artist) joined with ", ".
fn as_text(v: &OwnedValue) -> Option<String> {
    as_string(v).or_else(|| {
        Vec::<String>::try_from(v.try_clone().ok()?)
            .ok()
            .map(|l| l.join(", "))
    })
}

/// The first MPRIS player (bus names in sorted order) whose PlaybackStatus is "Playing".
fn playing_track(conn: &zbus::blocking::Connection) -> Option<Track> {
    let dbus = zbus::blocking::fdo::DBusProxy::new(conn).ok()?;
    let mut names: Vec<String> = dbus
        .list_names()
        .ok()?
        .into_iter()
        .map(|n| n.to_string())
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        .collect();
    names.sort();
    let iface =
        zbus::names::InterfaceName::from_static_str("org.mpris.MediaPlayer2.Player").ok()?;
    for name in names {
        let Ok(props) = zbus::blocking::fdo::PropertiesProxy::builder(conn)
            .destination(name.as_str())
            .and_then(|b| b.path("/org/mpris/MediaPlayer2"))
            .and_then(|b| b.build())
        else {
            continue;
        };
        let status = props
            .get(iface.clone(), "PlaybackStatus")
            .ok()
            .and_then(|v| as_string(&v));
        if status.as_deref() != Some("Playing") {
            continue;
        }
        let meta: HashMap<String, OwnedValue> = props
            .get(iface.clone(), "Metadata")
            .ok()
            .and_then(|v| HashMap::<String, OwnedValue>::try_from(v).ok())
            .unwrap_or_default();
        let get = |k: &str| meta.get(k);
        let rate = props
            .get(iface.clone(), "Rate")
            .ok()
            .and_then(|v| f64::try_from(v).ok())
            .filter(|r| *r > 0.0 && *r <= 8.0)
            .unwrap_or(1.0);
        let position_us = props
            .get(iface, "Position")
            .ok()
            .and_then(|v| as_int(&v))
            .unwrap_or(0);
        return Some(Track {
            artist: get("xesam:artist").and_then(as_text).unwrap_or_default(),
            title: get("xesam:title").and_then(as_text).unwrap_or_default(),
            length_us: get("mpris:length").and_then(as_int).unwrap_or(0),
            position_us,
            read_at: Instant::now(),
            rate,
        });
    }
    None
}

/// `sakura-music nudge` appends "+500", "-500" or "0" (reset) lines to this file.
fn nudge_path() -> std::path::PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map_or_else(cache_dir, std::path::PathBuf::from)
        .join("sakura-lyrics.nudge")
}

/// Applies pending sync nudges to the current track and saves its offset.
fn take_nudges(s: &mut State) {
    let path = nudge_path();
    let taken = path.with_extension("taken");
    if std::fs::rename(&path, &taken).is_err() {
        return;
    }
    let text = std::fs::read_to_string(&taken).unwrap_or_default();
    let _ = std::fs::remove_file(&taken);
    if s.key.is_none() {
        return;
    }
    for l in text.lines().map(str::trim) {
        match l.parse::<i64>() {
            Ok(0) => s.offset_ms = 0,
            Ok(d) => s.offset_ms = (s.offset_ms + d).clamp(-60_000, 60_000),
            Err(_) => {}
        }
    }
    if let Some(p) = &s.offset_path {
        let _ = if s.offset_ms == 0 {
            std::fs::remove_file(p)
        } else {
            std::fs::write(p, s.offset_ms.to_string())
        };
    }
    let secs = s.offset_ms.abs() as f64 / 1000.0;
    let msg = match s.offset_ms.signum() {
        0 => "lyrics sync: reset".to_owned(),
        1 => format!("lyrics sync: {secs:.1}s sooner"),
        _ => format!("lyrics sync: {secs:.1}s later"),
    };
    s.note = Some((msg, Instant::now()));
}

fn poll(state: Shared) {
    // A short call timeout so one frozen player can't stall position updates (default: 25 s).
    let conn = zbus::blocking::connection::Builder::session()
        .map(|b| b.method_timeout(Duration::from_millis(500)))
        .and_then(zbus::blocking::connection::Builder::build)
        .ok();
    loop {
        let track = conn.as_ref().and_then(playing_track);
        if let Ok(mut s) = state.lock() {
            match track {
                Some(t) => {
                    let key = (t.artist.clone(), t.title.clone());
                    let same_track = s.playing && s.key.as_ref() == Some(&key);
                    if s.key.as_ref() != Some(&key) {
                        s.key = Some(key.clone());
                        s.artist = t.artist.clone();
                        s.title = t.title.clone();
                        s.lines = None;
                        s.loading = true;
                        let length_s = t.length_us / 1_000_000;
                        let offset_path = cache_dir()
                            .join(format!("{}.offset", cache_key(&key.0, &key.1, length_s)));
                        s.offset_ms = std::fs::read_to_string(&offset_path)
                            .ok()
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        s.offset_path = Some(offset_path);
                        let st = Arc::clone(&state);
                        std::thread::spawn(move || {
                            let lines = fetch_lyrics(&key.0, &key.1, length_s);
                            if let Ok(mut s) = st.lock()
                                && s.key.as_ref() == Some(&key)
                            {
                                s.lines = Some(Arc::new(lines.unwrap_or_default()));
                                s.loading = false;
                            }
                        });
                    }
                    // Players report Position in coarse steps (Chromium: every 100 ms), so a
                    // sample is often a little stale. Keep our own clock running and only move
                    // it forward to a newer sample, or back on a real jump (seek, stall).
                    let reported = t.position_us / 1000;
                    let predicted = match s.pos_at {
                        Some(at) if same_track => {
                            s.pos_ms
                                + (t.read_at.saturating_duration_since(at).as_secs_f64()
                                    * 1000.0
                                    * s.rate) as i64
                        }
                        _ => reported,
                    };
                    s.pos_ms = if predicted - reported > RESYNC_MS {
                        reported
                    } else {
                        reported.max(predicted)
                    };
                    s.pos_at = Some(t.read_at);
                    s.rate = t.rate;
                    s.playing = true;
                }
                None => s.playing = false,
            }
            take_nudges(&mut s);
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

// ------------------------------------------------------------------ terminal loop
/// Like Python's shutil.get_terminal_size((60, 16)): $COLUMNS/$LINES, then the terminal, then the fallback.
fn term_size() -> (i64, i64) {
    let env = |k: &str| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse::<i64>().ok())
            .filter(|&v| v > 0)
    };
    let tty = terminal_size::terminal_size().map(|(w, h)| (i64::from(w.0), i64::from(h.0)));
    let cols = env("COLUMNS").or(tty.map(|t| t.0)).unwrap_or(60);
    let rows = env("LINES").or(tty.map(|t| t.1)).unwrap_or(16);
    (cols, rows)
}

// ------------------------------------------------------------------ panel width
/// Panel geometry from sakura-music: base width (px), screen width (px), kitty padding (px).
struct Panel {
    base: i64,
    screen: i64,
    pad: i64,
}
impl Panel {
    fn from_env() -> Option<Self> {
        let get = |k: &str| {
            std::env::var(k)
                .ok()?
                .parse::<i64>()
                .ok()
                .filter(|v| *v > 0)
        };
        Some(Self {
            base: get("SAKURA_LYR_W")?,
            screen: get("SAKURA_SCREEN_W")?,
            pad: get("SAKURA_LYR_PAD").unwrap_or(60),
        })
    }
    /// Width (px) that fits `cells` text cells, between the base width and the screen edge.
    fn width_for(&self, cells: i64) -> Option<i64> {
        let ws = rustix::termios::tcgetwinsize(std::io::stdout()).ok()?;
        if ws.ws_col == 0 || ws.ws_xpixel == 0 {
            return None;
        }
        let cell_px = f64::from(ws.ws_xpixel) / f64::from(ws.ws_col);
        let need = ((cells + 2) as f64 * cell_px).ceil() as i64;
        let max = (self.screen - self.pad - 80).max(self.base);
        Some(need.clamp(self.base, max))
    }
    /// Asks kitty to resize this panel, keeping it centred (the panel needs allow_remote_control).
    fn resize(&self, width: i64) {
        let left = ((self.screen - width - self.pad) / 2).max(0);
        if let Ok(mut child) = std::process::Command::new("kitten")
            .args([
                "@",
                "resize-os-window",
                "--self",
                "--no-response",
                "--action=os-panel",
                "--incremental",
                &format!("columns={width}px"),
                &format!("margin-left={left}"),
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            std::thread::spawn(move || child.wait());
        }
    }
}

/// Index of the line being sung at `pos` ms (-1 before the first line), like `port::current_index`.
fn current_index(lines: &[Value], pos: i64) -> i64 {
    let ms = |l: &Value| {
        l.get("$tuple")
            .and_then(|t| t.get(0))
            .and_then(Value::as_i64)
    };
    lines
        .iter()
        .take_while(|l| ms(l).is_some_and(|m| m <= pos + LEAD_MS))
        .count() as i64
        - 1
}

fn main() {
    let state: Shared = Arc::default();
    let out = std::io::stdout();
    let mut out = out.lock();
    if out.write_all(b"\x1b[?25l\x1b[?7l\x1b[2J").is_err() {
        return;
    }
    {
        let st = Arc::clone(&state);
        std::thread::spawn(move || poll(st));
    }
    let frame_time = Duration::from_micros(1_000_000 / fps());
    let mut disp = 0.0_f64;
    let (mut cur_idx, mut prev_idx, mut changed_at) = (-2_i64, -2_i64, None::<Instant>);
    let mut track_shown: Option<(String, String)> = None;
    let panel = Panel::from_env();
    let mut panel_w = panel.as_ref().map_or(0, |p| p.base);
    // wrapped lyrics, rebuilt only when the lyrics or the width change
    let mut wrapped: Option<(Arc<Vec<Value>>, i64, Vec<view::Block>)> = None;
    let mut last_frame = String::new();
    let mut last_tick = Instant::now();
    loop {
        let dt = last_tick.elapsed().as_secs_f64().min(0.1);
        last_tick = Instant::now();
        let (cols, rows) = term_size();
        let (title, artist, lines, loading, pos, note) = match state.lock() {
            Ok(s) => {
                let extra = match (s.playing, s.pos_at) {
                    (true, Some(at)) => (at.elapsed().as_secs_f64() * 1000.0 * s.rate) as i64,
                    _ => 0,
                };
                let note = s
                    .note
                    .as_ref()
                    .filter(|(_, at)| at.elapsed().as_secs_f64() < NOTE_SECS)
                    .map(|(m, _)| m.clone());
                (
                    s.title.clone(),
                    s.artist.clone(),
                    s.lines.clone(),
                    s.loading,
                    s.pos_ms + extra + s.offset_ms,
                    note,
                )
            }
            Err(_) => return,
        };
        let shown = (title.clone(), artist.clone());
        if track_shown.as_ref() != Some(&shown) {
            // widen (or shrink back) the panel so the whole title and artist fit, centred
            if let Some(p) = &panel
                && !title.is_empty()
            {
                let cells = view::width(&format!("♪ {title}")).max(view::width(&artist));
                if let Some(w) = p.width_for(cells)
                    && w != panel_w
                {
                    p.resize(w);
                    panel_w = w;
                }
            }
            track_shown = Some(shown);
        }
        let artist = note.unwrap_or(artist);
        let blocks = match lines.as_ref().filter(|l| !l.is_empty()) {
            Some(ls) => {
                if !wrapped
                    .as_ref()
                    .is_some_and(|(l, c, _)| Arc::ptr_eq(l, ls) && *c == cols)
                {
                    wrapped = Some((Arc::clone(ls), cols, view::blocks(ls, cols)));
                }
                let blocks = wrapped.as_ref().map(|w| w.2.as_slice()).unwrap_or_default();
                let idx = current_index(ls, pos);
                if idx != cur_idx {
                    (prev_idx, cur_idx, changed_at) = (cur_idx, idx, Some(Instant::now()));
                }
                // time-based exponential easing: same speed at any frame rate
                let target = view::scroll_target(blocks, idx, rows) as f64;
                disp += (target - disp) * (1.0 - (-dt / EASE_TAU).exp());
                if (target - disp).abs() < 0.01 {
                    disp = target;
                }
                Some(blocks)
            }
            None => lines.as_ref().map(|_| &[][..]),
        };
        let fade_elapsed = changed_at.map_or(1e9, |t| t.elapsed().as_secs_f64());
        if let Some(frame) = view::render(
            cols,
            rows,
            &title,
            &artist,
            blocks,
            loading,
            cur_idx,
            prev_idx,
            disp,
            fade_elapsed,
        ) && frame != last_frame
        {
            if out
                .write_all(frame.as_bytes())
                .and_then(|()| out.flush())
                .is_err()
            {
                return; // the panel closed
            }
            last_frame = frame;
        }
        std::thread::sleep(frame_time.saturating_sub(last_tick.elapsed()));
    }
}

/// The cases rust-anything recorded from the Python original, replayed against `port.rs`
/// (port-report/REPORT.md has the result of the port).
#[cfg(test)]
#[path = "../../../../../rust/port_cases.rs"]
mod port_cases;
#[cfg(test)]
mod recorded {
    use super::port;
    use super::port_cases::*;
    use serde_json::Value;

    #[test]
    fn match_the_python() {
        replay(include_str!("../port-cases.jsonl"), |f, a| {
            let arg = |i: usize| a.get(i);
            let s = |i: usize| str_arg(arg(i)?);
            let n = |i: usize| i64_arg(arg(i)?);
            let x = |i: usize| f64_arg(arg(i)?);
            let l = |i: usize| vec_arg(arg(i)?);
            Some(match f {
                "rgb" => port::rgb(arg(0)?.clone()),
                "fg" => port::fg(arg(0)?.clone()),
                "mix" => port::mix(arg(0)?.clone(), arg(1)?.clone(), arg(2)?.clone()),
                "centre" => port::centre(s(0)?, n(1)?).map(Value::from),
                "marquee" => port::marquee(s(0)?, n(1)?, x(2)?).map(Value::from),
                "parse_lrc" => port::parse_lrc(s(0)?).map(Value::from),
                "clean_title" => port::clean_title(s(0)?).map(Value::from),
                "candidates" => port::candidates(s(0)?, s(1)?),
                "blocks_for" => port::blocks_for(l(0)?, n(1)?).map(Value::from),
                "current_index" => port::current_index(l(0)?, n(1)?).map(Value::from),
                "scroll_target" => port::scroll_target(l(0)?, n(1)?, n(2)?, n(3)?).map(Value::from),
                "ease" => port::ease(x(0)?, n(1)?),
                "render" => {
                    let lines = match arg(4)? {
                        Value::Null => None,
                        v => Some(vec_arg(v)?),
                    };
                    port::render(
                        n(0)?,
                        n(1)?,
                        s(2)?,
                        s(3)?,
                        lines,
                        bool_arg(arg(5)?)?,
                        n(6)?,
                        n(7)?,
                        x(8)?,
                        x(9)?,
                        x(10)?,
                    )
                    .map(Value::from)
                }
                _ => return None,
            })
        });
    }
}
