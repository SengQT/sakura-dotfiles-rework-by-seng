#!/usr/bin/env python3
"""Super+T : theme carousel.

The previous, current and next themes are shown as wallpaper cards; the row loops.
  ← / →, scroll, or click a side card   slide to the previous / next theme
  Enter or click the middle card         apply it (runs sakura-theme <theme>)
  A                                      wallpaper animation on/off
  Esc, Super+T again, click outside      close
"""
import math
import os
import re
import subprocess
import sys
import threading

import warnings

# gtk4-layer-shell must be loaded before libwayland, which python can't order: restart preloaded
LS_LIB = "/usr/lib/libgtk4-layer-shell.so"
if os.path.exists(LS_LIB) and LS_LIB not in os.environ.get("LD_PRELOAD", ""):
    os.environ["LD_PRELOAD"] = ":".join(filter(None, [LS_LIB, os.environ.get("LD_PRELOAD")]))
    os.execv(sys.executable, [sys.executable, *sys.argv])

import gi  # noqa: E402

for lib, ver in (("Gtk", "4.0"), ("Gdk", "4.0"), ("Gsk", "4.0"), ("Graphene", "1.0"), ("Gtk4LayerShell", "1.0")):
    gi.require_version(lib, ver)
warnings.filterwarnings("ignore", category=DeprecationWarning)   # Gdk.Texture.new_for_pixbuf: still the simplest way in
from gi.repository import Gdk, GdkPixbuf, GLib, Graphene, Gsk, Gtk  # noqa: E402
from gi.repository import Gtk4LayerShell as LayerShell  # noqa: E402

# loaded now: don't pass the preload on to sakura-theme and the dock it restarts (a GTK3 app,
# whose layer window breaks with gtk4-layer-shell preloaded)
_rest = [p for p in os.environ.get("LD_PRELOAD", "").split(":") if p and p != LS_LIB]
if _rest:
    os.environ["LD_PRELOAD"] = ":".join(_rest)
else:
    os.environ.pop("LD_PRELOAD", None)

DIR = os.path.expanduser("~/.config/sakura-themes")
SWITCH = os.path.join(DIR, "sakura-theme")
NOANIM = os.path.join(DIR, "no-animation")
CARD_W, CARD_H = 720, 405          # middle card; side cards are SIDE times smaller
SIDE = 0.66
STEP = CARD_W / 2 + 48 + CARD_W * SIDE / 2   # centre-to-centre distance of neighbouring cards
DOTS = ("mist", "slate", "sakura", "branch", "bird")   # palette swatches under the card

CSS = """
window, window.background { background-color: rgba(8, 10, 18, 0.55); }
#name { color: #ffffff; font-size: 30px; font-weight: 800; }
#desc { color: rgba(255,255,255,0.80); font-size: 15px; }
#hint { color: rgba(255,255,255,0.55); font-size: 12px; margin-top: 18px; }
"""


def parse_conf(text, home):
    """theme.conf is shell (KEY="value"); only plain assignments and $HOME are used."""
    conf = {}
    for m in re.finditer(r'^([A-Z_]+)="([^"]*)"', text, re.M):
        conf[m[1]] = m[2].replace("$HOME", home)
    return conf


def parse_colors(css):
    """colors.css: name -> colour of every @define-color (a later one wins)"""
    return dict(re.findall(r"@define-color\s+(\S+)\s+([^;]+);", css))


def rounded(rect, radius):
    # init_from_rect's return value is a broken copy in PyGObject: init in place, keep this object
    rr = Gsk.RoundedRect()
    rr.init_from_rect(rect, radius)
    return rr


def rgba(spec):
    c = Gdk.RGBA()
    c.parse(spec)
    return c


def load_themes():
    themes = []
    for key in sorted(os.listdir(DIR)):
        conf_path = os.path.join(DIR, key, "theme.conf")
        if key == "current" or not os.path.isfile(conf_path):
            continue
        conf = parse_conf(open(conf_path).read(), os.path.expanduser("~"))
        colors = parse_colors(open(os.path.join(DIR, key, "colors.css")).read())
        pics = [p for p in (conf.get("STILL"), conf.get("WALLPAPER")) if p and os.path.isfile(p)]
        themes.append(dict(key=key, name=conf.get("NAME", key), desc=conf.get("DESC", ""), pic=pics[0] if pics else None,
                           dots=[rgba(colors[d]) for d in DOTS if d in colors],
                           fill=rgba(colors.get("mist", "#333")), texture=None))
    return themes


def wrap(rel, n):
    """distance in the loop, in (-n/2, n/2]"""
    return (rel + n / 2) % n - n / 2


def card_style(rel):
    """[x offset from the centre, scale, opacity, rim] of the card `rel` places from the middle"""
    a = abs(rel)
    scale = 1 - (1 - SIDE) * min(a, 1) - 0.15 * max(a - 1, 0)
    alpha = (1 - 0.40 * min(a, 1)) * (1 if a <= 1 else max(0.0, 1 - (a - 1) / 0.9))
    return [rel * STEP, scale, alpha, max(0.0, 1 - a * 2)]


def card_at(dx):
    """-1, 0 or 1 for the card dx pixels right of the centre (None between cards)"""
    rel = dx / STEP
    return round(rel) if abs(rel - round(rel)) < 0.5 * (1 if round(rel) == 0 else SIDE) * CARD_W / STEP else None


def ease(pos, target, dt):
    """one animation step: ease out towards target, frame-rate independent; lands exactly when close"""
    pos += (target - pos) * (1 - math.exp(-dt * 12))
    return target if abs(target - pos) < 0.002 else pos


class Carousel(Gtk.Widget):
    def __init__(self, themes, start, on_change):
        super().__init__()
        self.themes, self.n = themes, len(themes)
        self.pos = self.target = start
        self.on_change = on_change
        self.last = self.tick = None
        self.set_size_request(int(STEP * 2 + CARD_W * SIDE), CARD_H + 70)
        self.set_hexpand(True)

    @property
    def selected(self):
        return self.target % self.n

    def go(self, step):
        self.target += step
        self.on_change()
        if self.tick is None:
            self.last = None
            self.tick = self.add_tick_callback(self.animate)

    def animate(self, _widget, clock):
        now = clock.get_frame_time() / 1e6
        dt = 0.0 if self.last is None else min(now - self.last, 0.05)
        self.last = now
        self.pos = ease(self.pos, self.target, dt)
        if self.pos == self.target:
            self.tick = None
        self.queue_draw()
        return self.tick is not None

    def do_snapshot(self, snap):
        cx, cy = self.get_width() / 2, CARD_H / 2 + 10
        cards = []
        for i, t in enumerate(self.themes):
            rel = wrap(i - self.pos, self.n)
            if abs(rel) < 1.95:
                cards.append((abs(rel), rel, t))
        for a, rel, t in sorted(cards, key=lambda c: -c[0]):      # far cards first, the middle one on top
            dx, scale, alpha, focus = card_style(rel)
            w, h = CARD_W * scale, CARD_H * scale
            rect = Graphene.Rect().init(cx + dx - w / 2, cy - h / 2, w, h)
            rr = rounded(rect, 18 * scale)
            snap.push_opacity(alpha)
            snap.append_outset_shadow(rr, rgba("rgba(0,0,0,0.45)"), 0, 10 * scale, 0, 28 * scale)
            snap.push_rounded_clip(rr)
            if t["texture"]:
                snap.append_texture(t["texture"], rect)
            else:
                snap.append_color(t["fill"], rect)
            snap.pop()
            if focus > 0:                                             # white rim only on the middle card
                rim = rgba(f"rgba(255,255,255,{0.9 * focus})")
                snap.append_border(rr, [3, 3, 3, 3], [rim] * 4)
            snap.pop()
        # palette of the selected theme, and one dot per theme (the loop position)
        y = cy + CARD_H / 2 + 26
        sel = self.themes[self.selected]["dots"]
        for k, c in enumerate(sel):
            self.dot(snap, cx + (k - (len(sel) - 1) / 2) * 30, y, 10, c)
        for i in range(self.n):
            near = max(0.0, 1 - abs(wrap(i - self.pos, self.n)))
            self.dot(snap, cx + (i - (self.n - 1) / 2) * 18, y + 30, 3 + 2 * near, rgba(f"rgba(255,255,255,{0.35 + 0.6 * near})"))

    @staticmethod
    def dot(snap, x, y, r, color):
        rr = rounded(Graphene.Rect().init(x - r, y - r, 2 * r, 2 * r), r)
        snap.push_rounded_clip(rr)
        snap.append_color(color, rr.bounds)
        snap.pop()
        snap.append_border(rr, [1, 1, 1, 1], [rgba("rgba(255,255,255,0.6)")] * 4)


class Picker(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="io.github.sakura.ThemePicker")
        self.win = None

    def do_activate(self):
        if self.win:                       # Super+T while open: close (like the app launcher)
            self.quit()
            return
        themes = load_themes()
        if not themes:
            sys.exit("no themes in " + DIR)
        current = os.path.basename(os.path.realpath(os.path.join(DIR, "current")))
        start = next((i for i, t in enumerate(themes) if t["key"] == current), 0)
        self.current = current

        css = Gtk.CssProvider()
        css.load_from_string(CSS)
        Gtk.StyleContext.add_provider_for_display(Gdk.Display.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)

        self.win = win = Gtk.ApplicationWindow(application=self)
        LayerShell.init_for_window(win)
        LayerShell.set_layer(win, LayerShell.Layer.OVERLAY)
        LayerShell.set_namespace(win, "sakura-theme-picker")
        LayerShell.set_keyboard_mode(win, LayerShell.KeyboardMode.EXCLUSIVE)
        for edge in (LayerShell.Edge.TOP, LayerShell.Edge.BOTTOM, LayerShell.Edge.LEFT, LayerShell.Edge.RIGHT):
            LayerShell.set_anchor(win, edge, True)

        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, valign=Gtk.Align.CENTER)
        self.carousel = Carousel(themes, start, self.update)
        self.name, self.desc, self.hint = (Gtk.Label(name=n) for n in ("name", "desc", "hint"))
        for w in (self.carousel, self.name, self.desc, self.hint):
            box.append(w)
        win.set_child(box)

        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", self.key)
        win.add_controller(keys)
        scroll = Gtk.EventControllerScroll(flags=Gtk.EventControllerScrollFlags.BOTH_AXES | Gtk.EventControllerScrollFlags.DISCRETE)
        scroll.connect("scroll", lambda _c, dx, dy: self.carousel.go(1 if (dy or dx) > 0 else -1) or True)
        win.add_controller(scroll)
        click = Gtk.GestureClick()
        click.connect("released", self.click)
        win.add_controller(click)

        self.update()
        win.present()
        # decode the pictures (~100 ms each) off the main thread, nearest cards first,
        # so the window opens at once and sliding never stutters
        order = sorted(range(len(themes)), key=lambda i: abs(wrap(i - start, len(themes))))
        threading.Thread(target=self.load, args=([themes[i] for i in order],), daemon=True).start()

    def load(self, themes):
        for t in themes:
            if not t["pic"]:
                continue
            try:
                pix = GdkPixbuf.Pixbuf.new_from_file_at_scale(t["pic"], CARD_W * 2, CARD_H * 2, False)
            except GLib.Error:
                continue
            GLib.idle_add(self.loaded, t, pix)

    def loaded(self, t, pix):
        t["texture"] = Gdk.Texture.new_for_pixbuf(pix)
        self.carousel.queue_draw()

    def update(self):
        t = self.carousel.themes[self.carousel.selected]
        self.name.set_text(t["name"] + ("   ·   current" if t["key"] == self.current else ""))
        self.desc.set_text(t["desc"])
        anim = "off" if os.path.exists(NOANIM) else "on"
        self.hint.set_text(f"← →  choose     Enter  apply     A  wallpaper animation: {anim}     Esc  close")

    def apply(self):
        subprocess.Popen([SWITCH, self.carousel.themes[self.carousel.selected]["key"]], start_new_session=True)
        self.quit()

    def key(self, _ctrl, keyval, _code, _state):
        name = Gdk.keyval_name(keyval)
        if name in ("Left", "h", "Up", "ISO_Left_Tab"):
            self.carousel.go(-1)
        elif name in ("Right", "l", "Down", "Tab"):
            self.carousel.go(1)
        elif name in ("Return", "KP_Enter", "space"):
            self.apply()
        elif name in ("a", "A"):
            subprocess.run([SWITCH, "--animation"])
            self.update()
        elif name == "Escape":
            self.quit()
        else:
            return False
        return True

    def click(self, _gesture, _n, x, y):
        box = self.carousel.compute_bounds(self.win)[1]
        if not box.contains_point(Graphene.Point().init(x, y)):
            self.quit()                    # clicked outside the cards
            return
        card = card_at(x - box.get_x() - self.carousel.get_width() / 2)
        if card == 0:
            self.apply()
        elif card:
            self.carousel.go(card)
        else:
            self.quit()


if __name__ == "__main__":
    Picker().run(None)
