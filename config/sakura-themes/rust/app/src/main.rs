//! sakura-theme-picker — Super+T : theme carousel. Rust port of `../../picker.py`
//! (see ../DECISIONS.md): same window, keys and layout; the layout maths is
//! `port.rs`, checked against the Python with rust-anything.
//!   ← / →, scroll, or click a side card   slide to the previous / next theme
//!   Enter or click the middle card         apply it (runs sakura-theme <theme>)
//!   A                                      wallpaper animation on/off
//!   Esc, Super+T again, click outside      close

mod port;
mod pynum; // port.rs does its maths with Python's number type

use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, gdk_pixbuf, gio, glib, graphene, gsk};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use port::{CARD_H, CARD_W, SIDE, STEP};
use std::cell::{Cell, RefCell};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

const DOTS: [&str; 5] = ["mist", "slate", "sakura", "branch", "bird"]; // palette swatches under the card
const CSS: &str = "
window, window.background { background-color: rgba(8, 10, 18, 0.55); }
#name { color: #ffffff; font-size: 30px; font-weight: 800; }
#desc { color: rgba(255,255,255,0.80); font-size: 15px; }
#hint { color: rgba(255,255,255,0.55); font-size: 12px; margin-top: 18px; }
";

fn dir() -> PathBuf {
    PathBuf::from(env::var("HOME").unwrap_or_default()).join(".config/sakura-themes")
}

fn rgba(spec: &str) -> gdk::RGBA {
    gdk::RGBA::parse(spec.trim()).unwrap_or(gdk::RGBA::TRANSPARENT)
}

pub struct Theme {
    key: String,
    name: String,
    desc: String,
    pic: Option<PathBuf>,
    dots: Vec<gdk::RGBA>,
    fill: gdk::RGBA,
    texture: RefCell<Option<gdk::Texture>>,
}

fn load_themes() -> Vec<Theme> {
    let home = env::var("HOME").unwrap_or_default();
    let mut keys: Vec<String> = fs::read_dir(dir())
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|k| k != "current" && dir().join(k).join("theme.conf").is_file())
        .collect();
    keys.sort();
    keys.into_iter()
        .map(|key| {
            let read = |f: &str| fs::read_to_string(dir().join(&key).join(f)).unwrap_or_default();
            let conf =
                port::parse_conf(read("theme.conf"), home.clone().into()).unwrap_or_default();
            let colors = port::parse_colors(read("colors.css")).unwrap_or_default();
            let get = |v: &serde_json::Value, k: &str| {
                v.get(k).and_then(|s| s.as_str()).map(str::to_owned)
            };
            let pic = ["STILL", "WALLPAPER"]
                .iter()
                .filter_map(|k| get(&conf, k))
                .map(PathBuf::from)
                .find(|p| p.is_file());
            Theme {
                name: get(&conf, "NAME").unwrap_or_else(|| key.clone()),
                desc: get(&conf, "DESC").unwrap_or_default(),
                pic,
                dots: DOTS
                    .iter()
                    .filter_map(|d| get(&colors, d))
                    .map(|c| rgba(&c))
                    .collect(),
                fill: rgba(&get(&colors, "mist").unwrap_or_else(|| "#333".into())),
                texture: RefCell::new(None),
                key,
            }
        })
        .collect()
}

fn wrap(rel: f64, n: usize) -> f64 {
    port::wrap(rel.into(), (n as f64).into()).map_or(0.0, pynum::Num::f)
}

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct Carousel {
        pub themes: RefCell<Vec<Theme>>,
        pub pos: Cell<f64>,
        pub target: Cell<i64>,
        pub last: Cell<Option<f64>>,
        pub ticking: Cell<bool>,
        pub on_change: RefCell<Option<Box<dyn Fn()>>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Carousel {
        const NAME: &'static str = "SakuraCarousel";
        type Type = super::Carousel;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Carousel {}

    impl WidgetImpl for Carousel {
        fn snapshot(&self, snap: &gtk::Snapshot) {
            let themes = self.themes.borrow();
            let n = themes.len();
            let pos = self.pos.get();
            let (cx, cy) = (f64::from(self.obj().width()) / 2.0, CARD_H / 2.0 + 10.0);
            let mut cards: Vec<(f64, &Theme)> = themes
                .iter()
                .enumerate()
                .map(|(i, t)| (wrap(i as f64 - pos, n), t))
                .filter(|(rel, _)| rel.abs() < 1.95)
                .collect();
            cards.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs())); // far cards first, the middle one on top
            for (rel, t) in cards {
                let s: Vec<f64> = port::card_style(rel.into())
                    .unwrap_or_default()
                    .into_iter()
                    .map(pynum::Num::f)
                    .collect();
                let (dx, scale, alpha, focus) = (s[0], s[1], s[2], s[3]);
                let (w, h) = (CARD_W * scale, CARD_H * scale);
                let rect = rect(cx + dx - w / 2.0, cy - h / 2.0, w, h);
                let rr = gsk::RoundedRect::from_rect(rect, (18.0 * scale) as f32);
                snap.push_opacity(alpha);
                snap.append_outset_shadow(
                    &rr,
                    &rgba("rgba(0,0,0,0.45)"),
                    0.0,
                    (10.0 * scale) as f32,
                    0.0,
                    (28.0 * scale) as f32,
                );
                snap.push_rounded_clip(&rr);
                match &*t.texture.borrow() {
                    Some(tex) => snap.append_texture(tex, &rect),
                    None => snap.append_color(&t.fill, &rect),
                }
                snap.pop();
                if focus > 0.0 {
                    // white rim only on the middle card
                    snap.append_border(
                        &rr,
                        &[3.0; 4],
                        &[gdk::RGBA::new(1.0, 1.0, 1.0, (0.9 * focus) as f32); 4],
                    );
                }
                snap.pop();
            }
            // palette of the selected theme, and one dot per theme (the loop position)
            let y = cy + CARD_H / 2.0 + 26.0;
            let sel = &themes[self.target.get().rem_euclid(n as i64) as usize].dots;
            for (k, c) in sel.iter().enumerate() {
                dot(
                    snap,
                    cx + (k as f64 - (sel.len() as f64 - 1.0) / 2.0) * 30.0,
                    y,
                    10.0,
                    c,
                );
            }
            for i in 0..n {
                let near = (1.0 - wrap(i as f64 - pos, n).abs()).max(0.0);
                let c = gdk::RGBA::new(1.0, 1.0, 1.0, (0.35 + 0.6 * near) as f32);
                dot(
                    snap,
                    cx + (i as f64 - (n as f64 - 1.0) / 2.0) * 18.0,
                    y + 30.0,
                    3.0 + 2.0 * near,
                    &c,
                );
            }
        }
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> graphene::Rect {
        graphene::Rect::new(x as f32, y as f32, w as f32, h as f32)
    }

    fn dot(snap: &gtk::Snapshot, x: f64, y: f64, r: f64, color: &gdk::RGBA) {
        let rr = gsk::RoundedRect::from_rect(rect(x - r, y - r, 2.0 * r, 2.0 * r), r as f32);
        snap.push_rounded_clip(&rr);
        snap.append_color(color, rr.bounds());
        snap.pop();
        snap.append_border(&rr, &[1.0; 4], &[gdk::RGBA::new(1.0, 1.0, 1.0, 0.6); 4]);
    }
}

glib::wrapper! {
    pub struct Carousel(ObjectSubclass<imp::Carousel>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

impl Carousel {
    fn new(themes: Vec<Theme>, start: usize) -> Self {
        let c: Self = glib::Object::new();
        let imp = c.imp();
        imp.themes.replace(themes);
        imp.pos.set(start as f64);
        imp.target.set(start as i64);
        c.set_size_request((STEP * 2.0 + CARD_W * SIDE) as i32, (CARD_H + 70.0) as i32);
        c.set_hexpand(true);
        c
    }

    fn selected(&self) -> usize {
        let n = self.imp().themes.borrow().len() as i64;
        self.imp().target.get().rem_euclid(n) as usize
    }

    fn go(&self, step: i64) {
        let imp = self.imp();
        imp.target.set(imp.target.get() + step);
        if let Some(f) = &*imp.on_change.borrow() {
            f();
        }
        if imp.ticking.replace(true) {
            return;
        }
        imp.last.set(None);
        self.add_tick_callback(|c, clock| {
            let imp = c.imp();
            let now = clock.frame_time() as f64 / 1e6;
            let dt = imp
                .last
                .replace(Some(now))
                .map_or(0.0, |last| (now - last).min(0.05));
            let target = imp.target.get() as f64;
            imp.pos.set(
                port::ease(imp.pos.get().into(), target.into(), dt.into())
                    .map_or(target, pynum::Num::f),
            );
            c.queue_draw();
            let done = imp.pos.get() == target;
            imp.ticking.set(!done);
            if done {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }
}

/// Decode a picture at card size, off the main thread: the pixels and their layout.
fn decode(path: &Path) -> Option<(glib::Bytes, i32, i32, usize, bool)> {
    let pix = gdk_pixbuf::Pixbuf::from_file_at_scale(
        path,
        (CARD_W * 2.0) as i32,
        (CARD_H * 2.0) as i32,
        false,
    )
    .ok()?;
    Some((
        pix.read_pixel_bytes(),
        pix.width(),
        pix.height(),
        pix.rowstride() as usize,
        pix.has_alpha(),
    ))
}

fn switch() -> Command {
    let mut c = Command::new(dir().join("sakura-theme"));
    c.env_remove("LD_PRELOAD"); // never hand a layer-shell preload on to the dock it restarts
    c
}

fn activate(app: &gtk::Application) {
    if let Some(win) = app.active_window() {
        win.close(); // Super+T while open: close (like the app launcher)
        return;
    }
    let themes = load_themes();
    if themes.is_empty() {
        eprintln!("no themes in {}", dir().display());
        app.quit();
        return;
    }
    let current = fs::canonicalize(dir().join("current"))
        .ok()
        .and_then(|p| p.file_name().map(|f| f.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let start = themes.iter().position(|t| t.key == current).unwrap_or(0);
    let n = themes.len();
    let pics: Vec<(usize, PathBuf)> = {
        let mut order: Vec<usize> = (0..n).collect();
        // nearest cards first, so the window opens at once and sliding never stutters
        order.sort_by(|&a, &b| {
            wrap(a as f64 - start as f64, n)
                .abs()
                .total_cmp(&wrap(b as f64 - start as f64, n).abs())
        });
        order
            .into_iter()
            .filter_map(|i| themes[i].pic.clone().map(|p| (i, p)))
            .collect()
    };

    let css = gtk::CssProvider::new();
    css.load_from_string(CSS);
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("a display"),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let win = gtk::ApplicationWindow::new(app);
    win.init_layer_shell();
    win.set_layer(Layer::Overlay);
    win.set_namespace(Some("sakura-theme-picker"));
    win.set_keyboard_mode(KeyboardMode::Exclusive);
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        win.set_anchor(edge, true);
    }

    let labels: Vec<gtk::Label> = ["name", "desc", "hint"]
        .iter()
        .map(|n| gtk::Label::builder().name(*n).build())
        .collect();
    let carousel = Carousel::new(themes, start);
    let update = {
        let (labels, c) = (labels.clone(), carousel.clone());
        std::rc::Rc::new(move || {
            let themes = c.imp().themes.borrow();
            let t = &themes[c.selected()];
            labels[0].set_text(&format!(
                "{}{}",
                t.name,
                if t.key == current {
                    "   ·   current"
                } else {
                    ""
                }
            ));
            labels[1].set_text(&t.desc);
            let anim = if dir().join("no-animation").exists() {
                "off"
            } else {
                "on"
            };
            labels[2].set_text(&format!(
                "← →  choose     Enter  apply     A  wallpaper animation: {anim}     Esc  close"
            ));
        })
    };
    carousel.imp().on_change.replace(Some(Box::new({
        let u = update.clone();
        move || u()
    })));

    let bx = gtk::Box::new(gtk::Orientation::Vertical, 0);
    bx.set_valign(gtk::Align::Center);
    bx.append(&carousel);
    for l in &labels {
        bx.append(l);
    }
    win.set_child(Some(&bx));

    let apply = {
        let (c, w) = (carousel.clone(), win.clone());
        move || {
            let key = c.imp().themes.borrow()[c.selected()].key.clone();
            let _ = switch().arg(key).process_group(0).spawn();
            w.close();
        }
    };

    let keys = gtk::EventControllerKey::new();
    keys.connect_key_pressed({
        let (c, w, apply, update) = (carousel.clone(), win.clone(), apply.clone(), update.clone());
        move |_, key, _, _| {
            match key.name().as_deref() {
                Some("Left" | "h" | "Up" | "ISO_Left_Tab") => c.go(-1),
                Some("Right" | "l" | "Down" | "Tab") => c.go(1),
                Some("Return" | "KP_Enter" | "space") => apply(),
                Some("a" | "A") => {
                    let _ = switch().arg("--animation").status();
                    update();
                }
                Some("Escape") => w.close(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        }
    });
    win.add_controller(keys);

    let scroll = gtk::EventControllerScroll::new(
        gtk::EventControllerScrollFlags::BOTH_AXES | gtk::EventControllerScrollFlags::DISCRETE,
    );
    scroll.connect_scroll({
        let c = carousel.clone();
        move |_, dx, dy| {
            c.go(if (if dy != 0.0 { dy } else { dx }) > 0.0 {
                1
            } else {
                -1
            });
            glib::Propagation::Stop
        }
    });
    win.add_controller(scroll);

    let click = gtk::GestureClick::new();
    click.connect_released({
        let (c, w) = (carousel.clone(), win.clone());
        move |_, _, x, y| {
            let inside = c
                .compute_bounds(&w)
                .filter(|b| b.contains_point(&graphene::Point::new(x as f32, y as f32)));
            let Some(b) = inside else {
                w.close(); // clicked outside the cards
                return;
            };
            match port::card_at((x - f64::from(b.x()) - f64::from(c.width()) / 2.0).into())
                .ok()
                .and_then(|v| v.as_i64())
            {
                Some(0) => apply(),
                Some(card) => c.go(card),
                None => w.close(),
            }
        }
    });
    win.add_controller(click);

    update();
    win.present();

    // decode the pictures (~100 ms each) off the main thread, nearest cards first
    glib::MainContext::default().spawn_local(async move {
        for (i, path) in pics {
            let Ok(Some((bytes, w, h, stride, alpha))) =
                gio::spawn_blocking(move || decode(&path)).await
            else {
                continue;
            };
            let fmt = if alpha {
                gdk::MemoryFormat::R8g8b8a8
            } else {
                gdk::MemoryFormat::R8g8b8
            };
            let tex = gdk::MemoryTexture::new(w, h, fmt, &bytes, stride);
            carousel.imp().themes.borrow()[i]
                .texture
                .replace(Some(tex.upcast()));
            carousel.queue_draw();
        }
    });
}

fn main() -> glib::ExitCode {
    let app = gtk::Application::new(
        Some("io.github.sakura.ThemePicker"),
        gio::ApplicationFlags::empty(),
    );
    app.connect_activate(activate);
    app.run_with_args::<&str>(&[])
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
    use serde_json::{Value, json};

    use super::pynum::Num;

    fn num(v: &Value) -> Option<Num> {
        match v.as_i64() {
            Some(i) if !v.is_boolean() => Some(Num::Int(i)),
            _ => f64_arg(v).map(Num::Float),
        }
    }
    fn val(n: Num) -> Value {
        match n {
            Num::Int(i) => json!(i),
            Num::Float(f) => float_val(f),
        }
    }

    #[test]
    fn match_the_python() {
        replay(include_str!("../port-cases.jsonl"), |f, a| {
            let arg = |i: usize| a.get(i);
            Some(match f {
                "parse_conf" => port::parse_conf(str_arg(arg(0)?)?, arg(1)?.clone()),
                "parse_colors" => port::parse_colors(str_arg(arg(0)?)?),
                "wrap" => port::wrap(num(arg(0)?)?, num(arg(1)?)?).map(val),
                "card_style" => port::card_style(num(arg(0)?)?)
                    .map(|v| Value::from(v.into_iter().map(val).collect::<Vec<_>>())),
                "card_at" => port::card_at(num(arg(0)?)?),
                "ease" => port::ease(num(arg(0)?)?, num(arg(1)?)?, num(arg(2)?)?).map(val),
                _ => return None,
            })
        });
    }
}
