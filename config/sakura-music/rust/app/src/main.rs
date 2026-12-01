//! `sakura-lyrics`: the Rust replacement for lyrics.py (see ../DECISIONS.md).
//!
//! The drawing and parsing are the gated port in `../lyrics-rs/src/port.rs` (487/487 recorded
//! cases match the Python). This file is the I/O shell: the player over D-Bus (MPRIS), lyrics
//! from lrclib.net with the same cache files, and the 30 fps terminal loop.

#[path = "../../lyrics-rs/src/port.rs"]
#[expect(
    dead_code,
    reason = "the port also exports helpers only the recorded bindings use"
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
/// Frame rate: $SAKURA_LYRICS_FPS (music.sh sets the monitor refresh rate), 60 if unset, max 240.
fn fps() -> u64 {
    std::env::var("SAKURA_LYRICS_FPS")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .map_or(60, |f| f.round() as u64)
        .clamp(1, 240)
}
/// Push-up easing time constant (seconds): smaller = snappier.
const EASE_TAU: f64 = 0.10;

#[derive(Default)]
struct State {
    artist: String,
    title: String,
    pos_ms: i64,
    pos_at: Option<Instant>,
    playing: bool,
    key: Option<(String, String)>,
    lines: Option<Vec<Value>>, // None = not loaded yet
    loading: bool,
}
type Shared = Arc<Mutex<State>>;

// ------------------------------------------------------------------ lyrics (lrclib.net)
fn cache_dir() -> std::path::PathBuf {
    let home = std::env::var_os("HOME").unwrap_or_default();
    std::path::Path::new(&home).join(".cache/sakura-lyrics")
}

/// `Some(lines)` (empty = no synced lyrics) or `None` on a network error (not cached).
fn fetch_lyrics(artist: &str, title: &str, length_s: i64) -> Option<Vec<Value>> {
    let dir = cache_dir();
    let _ = std::fs::create_dir_all(&dir);
    let key = sha1_smol::Sha1::from(format!("{artist}\n{title}\n{length_s}"))
        .digest()
        .to_string();
    let path = dir.join(format!("{key}.lrc"));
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
                if length_s != 0 {
                    synced.sort_by(|a, b| {
                        (dur(a) - length_s as f64)
                            .abs()
                            .total_cmp(&(dur(b) - length_s as f64).abs())
                    });
                }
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
        return Some(Track {
            artist: get("xesam:artist").and_then(as_text).unwrap_or_default(),
            title: get("xesam:title").and_then(as_text).unwrap_or_default(),
            length_us: get("mpris:length").and_then(as_int).unwrap_or(0),
            position_us: props
                .get(iface, "Position")
                .ok()
                .and_then(|v| as_int(&v))
                .unwrap_or(0),
        });
    }
    None
}

fn poll(state: Shared) {
    let conn = zbus::blocking::Connection::session().ok();
    loop {
        let track = conn.as_ref().and_then(playing_track);
        if let Ok(mut s) = state.lock() {
            match track {
                Some(t) => {
                    let key = (t.artist.clone(), t.title.clone());
                    if s.key.as_ref() != Some(&key) {
                        s.key = Some(key.clone());
                        s.artist = t.artist.clone();
                        s.title = t.title.clone();
                        s.lines = None;
                        s.loading = true;
                        let length_s = t.length_us / 1_000_000;
                        let st = Arc::clone(&state);
                        std::thread::spawn(move || {
                            let lines = fetch_lyrics(&key.0, &key.1, length_s);
                            if let Ok(mut s) = st.lock()
                                && s.key.as_ref() == Some(&key)
                            {
                                s.lines = Some(lines.unwrap_or_default());
                                s.loading = false;
                            }
                        });
                    }
                    s.pos_ms = t.position_us / 1000;
                    s.pos_at = Some(Instant::now());
                    s.playing = true;
                }
                None => s.playing = false,
            }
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
    let start = Instant::now();
    let frame_time = Duration::from_micros(1_000_000 / fps());
    let mut disp = 0.0_f64;
    let (mut cur_idx, mut prev_idx, mut changed_at) = (-2_i64, -2_i64, None::<Instant>);
    let mut track_shown: Option<(String, String)> = None;
    let mut track_since = start;
    let mut last_frame = String::new();
    let mut last_tick = Instant::now();
    loop {
        let dt = last_tick.elapsed().as_secs_f64().min(0.1);
        last_tick = Instant::now();
        let (cols, rows) = term_size();
        let (title, artist, lines, loading, pos) = match state.lock() {
            Ok(s) => {
                let extra = match (s.playing, s.pos_at) {
                    (true, Some(at)) => at.elapsed().as_millis() as i64,
                    _ => 0,
                };
                (
                    s.title.clone(),
                    s.artist.clone(),
                    s.lines.clone(),
                    s.loading,
                    s.pos_ms + extra,
                )
            }
            Err(_) => return,
        };
        let shown = (title.clone(), artist.clone());
        if track_shown.as_ref() != Some(&shown) {
            track_shown = Some(shown);
            track_since = Instant::now();
        }
        if let Some(ls) = lines.as_ref().filter(|l| !l.is_empty()) {
            let idx = port::current_index(ls.clone(), pos).unwrap_or(-1);
            if idx != cur_idx {
                (prev_idx, cur_idx, changed_at) = (cur_idx, idx, Some(Instant::now()));
            }
            if let Ok(target) = port::scroll_target(ls.clone(), idx, cols, rows) {
                // time-based exponential easing: same speed at any frame rate
                let target = target as f64;
                disp += (target - disp) * (1.0 - (-dt / EASE_TAU).exp());
                if (target - disp).abs() < 0.01 {
                    disp = target;
                }
            }
        }
        let now = Instant::now();
        let fade_elapsed = changed_at.map_or(1e9, |t| now.duration_since(t).as_secs_f64());
        let marquee_elapsed = now.duration_since(track_since).as_secs_f64();
        if let Some(frame) = view::render(
            cols,
            rows,
            &title,
            &artist,
            lines.as_deref(),
            loading,
            cur_idx,
            prev_idx,
            disp,
            fade_elapsed,
            marquee_elapsed,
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
