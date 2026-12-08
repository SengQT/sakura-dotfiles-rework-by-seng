#!/usr/bin/env python3
"""Windows-style Wi-Fi flyout for waybar, talking to iwd over D-Bus.

Click the Wi-Fi icon to open; click it again, press Esc or click elsewhere to close.
Shows the connected network and everything in range; click a network to connect
(asks for the password inline when needed). Toggle Wi-Fi power and rescan in the header.
"""
import os
import signal
import sys

import gi
gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gtk, Gdk, GLib, GtkLayerShell  # noqa: E402

import dbus  # noqa: E402
import dbus.service  # noqa: E402
from dbus.mainloop.glib import DBusGMainLoop  # noqa: E402

IWD = "net.connman.iwd"
PROPS = "org.freedesktop.DBus.Properties"
AGENT_PATH = "/wifimenu/agent"
PIDFILE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "wifi-menu.pid")
BARS = ["󰤯", "󰤟", "󰤢", "󰤥", "󰤨"]
LOCK = "󰌾"

def palette():
    """The current theme's colours (@mist, @slate, @sakura, ...): sakura-themes/current/colors.css."""
    try:
        with open(os.path.expanduser("~/.config/sakura-themes/current/colors.css"), "rb") as f:
            return f.read()
    except OSError:   # no theme installed: GTK's own colours, the panel still opens
        return b""


CSS = b"""
* { font-family: "Adwaita Sans", "JetBrainsMono Nerd Font Propo", sans-serif;
    font-size: 13px; color: @slate; }
window { background: transparent; }
#panel { background: alpha(@mist, 0.80); border: 1px solid alpha(@slate, 0.18);
         border-radius: 16px; padding: 14px; }
#title { font-size: 15px; font-weight: 700; }
#section { font-size: 11px; font-weight: 700; color: @steel; margin: 12px 4px 4px 4px; }
#status { font-size: 11px; color: @steel; margin-top: 8px; }
#status.error { color: @sun; }
.icon { font-family: "JetBrainsMono Nerd Font Propo"; font-size: 18px; color: @bird; }
.lock { font-family: "JetBrainsMono Nerd Font Propo"; font-size: 12px; color: @steel; }
.sub  { font-size: 11px; color: @steel; font-weight: 400; }
.name { font-weight: 600; }
list, list row { background: transparent; }
list row { border-radius: 10px; padding: 0; }
list row:hover { background: alpha(@sakura, 0.20); }
list row:selected { background: alpha(@sakura, 0.28); }
#current { background: alpha(@bird, 0.14); border-radius: 10px; }
.netrow { padding: 8px 10px; }
button { background: alpha(@cloud, 0.9); border: 1px solid alpha(@slate, 0.15);
         border-radius: 8px; padding: 4px 12px; box-shadow: none; }
button:hover { background: alpha(@sakura, 0.35); }
button.primary { background: @sakura-dk; border-color: @sakura-dk; }
button.primary label { color: @on-accent; }
button.primary:hover { background: shade(@sakura-dk, 1.08); }
button.flat { background: transparent; border-color: transparent; padding: 4px 8px; }
button.flat:hover { background: alpha(@sakura, 0.25); }
entry { background: @field; border: 1px solid alpha(@slate, 0.2);
        border-radius: 8px; padding: 4px 8px; box-shadow: none; }
entry:focus { border-color: @sakura-dk; }
switch { border-radius: 12px; background: @haze; border: none; }
switch:checked { background: @sakura-dk; }
switch slider { border-radius: 12px; background: #ffffff; border: none; }
switch image { opacity: 0; }
scrollbar { background: transparent; }
scrollbar slider { background: alpha(@slate, 0.25); min-width: 4px; border-radius: 4px; }
"""


def strength(signal_100dbm):
    dbm = signal_100dbm / 100
    pct = max(0, min(100, 2 * (dbm + 100)))
    level = 4 if dbm >= -60 else 3 if dbm >= -67 else 2 if dbm >= -75 else 1 if dbm >= -85 else 0
    return int(pct), BARS[level]


class Agent(dbus.service.Object):
    """iwd asks us for the passphrase; we hand back what the user typed in the row."""

    def __init__(self, bus):
        super().__init__(bus, AGENT_PATH)
        self.pending = {}

    @dbus.service.method("net.connman.iwd.Agent", in_signature="o", out_signature="s")
    def RequestPassphrase(self, network):
        pw = self.pending.pop(str(network), None)
        if pw is None:
            raise dbus.exceptions.DBusException("No passphrase", name="net.connman.iwd.Agent.Error.Canceled")
        return pw

    @dbus.service.method("net.connman.iwd.Agent", in_signature="", out_signature="")
    def Release(self):
        pass

    @dbus.service.method("net.connman.iwd.Agent", in_signature="s", out_signature="")
    def Cancel(self, reason):
        pass


class WifiMenu(Gtk.Window):
    def __init__(self):
        super().__init__()
        self.bus = dbus.SystemBus()
        self.agent = Agent(self.bus)
        try:
            dbus.Interface(self.bus.get_object(IWD, "/net/connman/iwd"),
                           "net.connman.iwd.AgentManager").RegisterAgent(AGENT_PATH)
        except dbus.DBusException:
            pass
        self.dev_path = None
        self.expanded = None      # network path whose row is open
        self.dirty = False        # refresh deferred while user is typing
        self.busy = False

        self._setup_window()
        self._build()

        for sig in ("InterfacesAdded", "InterfacesRemoved"):
            self.bus.add_signal_receiver(lambda *a: self.refresh(), sig, "org.freedesktop.DBus.ObjectManager", IWD)
        self.bus.add_signal_receiver(self._on_props, "PropertiesChanged", PROPS, IWD, path_keyword="path")

        self.refresh()
        self.scan()

    # ---------- window ----------
    def _setup_window(self):
        GtkLayerShell.init_for_window(self)
        GtkLayerShell.set_namespace(self, "wifi-menu")
        GtkLayerShell.set_layer(self, GtkLayerShell.Layer.OVERLAY)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.TOP, True)
        GtkLayerShell.set_anchor(self, GtkLayerShell.Edge.RIGHT, True)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.TOP, 6)
        GtkLayerShell.set_margin(self, GtkLayerShell.Edge.RIGHT, 10)
        GtkLayerShell.set_keyboard_mode(self, GtkLayerShell.KeyboardMode.ON_DEMAND)

        screen = Gdk.Screen.get_default()
        visual = screen.get_rgba_visual()
        if visual:
            self.set_visual(visual)
        self.set_app_paintable(True)
        prov = Gtk.CssProvider()
        prov.load_from_data(palette() + CSS)
        Gtk.StyleContext.add_provider_for_screen(screen, prov, Gtk.STYLE_PROVIDER_PRIORITY_USER)

        self.connect("key-press-event", lambda w, e: e.keyval == Gdk.KEY_Escape and Gtk.main_quit())
        self.connect("focus-out-event", self._on_focus_out)
        self.connect("destroy", Gtk.main_quit)

    def _on_focus_out(self, *_):
        # small delay so clicks inside our own popovers/entries don't close us
        GLib.timeout_add(150, lambda: (not self.is_active() and Gtk.main_quit()) and False)
        return False

    def _build(self):
        panel = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, name="panel")
        panel.set_size_request(340, -1)
        self.add(panel)

        head = Gtk.Box(spacing=8)
        head.pack_start(Gtk.Label(label="Wi-Fi", name="title", xalign=0), True, True, 0)
        self.rescan_btn = Gtk.Button(label="󰑐")
        self.rescan_btn.get_style_context().add_class("flat")
        self.rescan_btn.set_tooltip_text("Rescan")
        self.rescan_btn.connect("clicked", lambda *_: self.scan())
        head.pack_start(self.rescan_btn, False, False, 0)
        self.power = Gtk.Switch(valign=Gtk.Align.CENTER)
        self.power_handler = self.power.connect("notify::active", self._on_power)
        head.pack_start(self.power, False, False, 0)
        panel.pack_start(head, False, False, 0)

        self.current_label = Gtk.Label(label="CONNECTED", name="section", xalign=0)
        panel.pack_start(self.current_label, False, False, 0)
        self.current_box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, name="current")
        panel.pack_start(self.current_box, False, False, 0)

        panel.pack_start(Gtk.Label(label="AVAILABLE NETWORKS", name="section", xalign=0), False, False, 0)
        scroller = Gtk.ScrolledWindow()
        scroller.set_policy(Gtk.PolicyType.NEVER, Gtk.PolicyType.AUTOMATIC)
        scroller.set_propagate_natural_height(True)
        scroller.set_max_content_height(380)
        self.listbox = Gtk.ListBox()
        self.listbox.set_selection_mode(Gtk.SelectionMode.NONE)
        self.listbox.set_activate_on_single_click(True)
        self.listbox.connect("row-activated", self._on_row_activated)
        scroller.add(self.listbox)
        panel.pack_start(scroller, True, True, 0)

        self.status = Gtk.Label(name="status", xalign=0)
        self.status.set_line_wrap(True)
        panel.pack_start(self.status, False, False, 0)

    # ---------- iwd ----------
    def _objects(self):
        om = dbus.Interface(self.bus.get_object(IWD, "/"), "org.freedesktop.DBus.ObjectManager")
        return om.GetManagedObjects()

    def _iface(self, path, iface):
        return dbus.Interface(self.bus.get_object(IWD, path), iface)

    def _on_props(self, iface, changed, invalidated, path=None):
        if iface in ("net.connman.iwd.Station", "net.connman.iwd.Device", "net.connman.iwd.Network"):
            if iface == "net.connman.iwd.Station" and "Scanning" in changed:
                self.rescan_btn.set_sensitive(not bool(changed["Scanning"]))
                if bool(changed["Scanning"]):
                    self.set_status("Scanning…")
                elif not self.busy:
                    self.set_status("")
            GLib.idle_add(self.refresh)

    def scan(self):
        if not self.dev_path:
            return
        try:
            self._iface(self.dev_path, "net.connman.iwd.Station").Scan()
        except dbus.DBusException:
            pass  # already scanning / busy

    def set_status(self, text, error=False):
        self.status.set_text(text)
        ctx = self.status.get_style_context()
        (ctx.add_class if error else ctx.remove_class)("error")

    def refresh(self):
        if self.expanded and self._typing():
            self.dirty = True
            return False
        self.dirty = False
        try:
            objs = self._objects()
        except dbus.DBusException as e:
            self.set_status(f"Can't reach iwd: {e.get_dbus_message()}", error=True)
            return False

        dev = next((p for p, i in objs.items() if "net.connman.iwd.Device" in i), None)
        powered = bool(dev and objs[dev]["net.connman.iwd.Device"].get("Powered"))
        self.dev_path = dev if dev and "net.connman.iwd.Station" in objs[dev] else None
        self.power.handler_block(self.power_handler)
        self.power.set_active(powered)
        self.power.handler_unblock(self.power_handler)
        self.power.set_sensitive(dev is not None)

        for c in self.current_box.get_children():
            self.current_box.remove(c)
        for c in self.listbox.get_children():
            self.listbox.remove(c)

        if not dev:
            self.set_status("No Wi-Fi adapter found.", error=True)
        if not self.dev_path:
            self.current_label.hide()
            self.current_box.hide()
            if dev and not powered:
                self._placeholder("Wi-Fi is turned off")
            self.show_all()
            self.current_label.hide()
            self.current_box.hide()
            return False

        station = objs[self.dev_path]["net.connman.iwd.Station"]
        connected = str(station.get("ConnectedNetwork", "")) or None
        state = str(station.get("State", ""))
        try:
            ordered = self._iface(self.dev_path, "net.connman.iwd.Station").GetOrderedNetworks()
        except dbus.DBusException:
            ordered = []
        signals = {str(p): int(s) for p, s in ordered}

        if connected and connected in objs:
            net = objs[connected]["net.connman.iwd.Network"]
            self.current_box.pack_start(self._current_row(connected, net, signals.get(connected), state), False, False, 0)

        others = [str(p) for p, _ in ordered if str(p) != connected and str(p) in objs]
        for path in others:
            self.listbox.add(self._net_row(path, objs[path]["net.connman.iwd.Network"], signals[path]))
        if not others:
            self._placeholder("Searching for networks…" if station.get("Scanning") else "No other networks found")

        self.show_all()
        self.current_label.set_visible(bool(connected))
        self.current_box.set_visible(bool(connected))
        return False

    def _typing(self):
        row = next((r for r in self.listbox.get_children() if getattr(r, "path", None) == self.expanded), None)
        return bool(row and row.entry and row.entry.get_text())

    def _placeholder(self, text):
        row = Gtk.ListBoxRow(activatable=False)
        lbl = Gtk.Label(label=text, xalign=0)
        lbl.get_style_context().add_class("sub")
        lbl.get_style_context().add_class("netrow")
        row.add(lbl)
        row.path = None
        row.entry = None
        self.listbox.add(row)

    def _labels(self, net, sig, extra):
        pct, icon = strength(sig) if sig is not None else (None, BARS[4])
        box = Gtk.Box(spacing=10)
        i = Gtk.Label(label=icon)
        i.get_style_context().add_class("icon")
        box.pack_start(i, False, False, 0)
        col = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        top = Gtk.Box(spacing=6)
        name = Gtk.Label(label=str(net.get("Name", "?")), xalign=0, ellipsize=3)
        name.get_style_context().add_class("name")
        top.pack_start(name, False, False, 0)
        if str(net.get("Type")) != "open":
            lk = Gtk.Label(label=LOCK)
            lk.get_style_context().add_class("lock")
            top.pack_start(lk, False, False, 0)
        col.pack_start(top, False, False, 0)
        parts = [extra] if extra else []
        parts.append("Secured" if str(net.get("Type")) != "open" else "Open")
        if pct is not None:
            parts.append(f"{pct}%")
        sub = Gtk.Label(label=" · ".join(parts), xalign=0)
        sub.get_style_context().add_class("sub")
        col.pack_start(sub, False, False, 0)
        box.pack_start(col, True, True, 0)
        return box

    def _current_row(self, path, net, sig, state):
        outer = Gtk.Box(orientation=Gtk.Orientation.VERTICAL)
        outer.get_style_context().add_class("netrow")
        label = {"connected": "Connected", "connecting": "Connecting…", "roaming": "Roaming…"}.get(state, state.capitalize())
        row = self._labels(net, sig, label)
        btn = Gtk.Button(label="Disconnect", valign=Gtk.Align.CENTER)
        btn.connect("clicked", lambda *_: self._disconnect())
        row.pack_end(btn, False, False, 0)
        outer.pack_start(row, False, False, 0)
        return outer

    def _net_row(self, path, net, sig):
        row = Gtk.ListBoxRow()
        row.path = path
        row.entry = None
        known = bool(net.get("KnownNetwork"))
        box = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=8)
        box.get_style_context().add_class("netrow")
        box.pack_start(self._labels(net, sig, "Saved" if known else None), False, False, 0)

        if path == self.expanded:
            needs_pw = str(net.get("Type")) == "psk" and not known
            actions = Gtk.Box(spacing=6)
            if needs_pw:
                row.entry = Gtk.Entry(placeholder_text="Password", visibility=False)
                row.entry.set_icon_from_icon_name(Gtk.EntryIconPosition.SECONDARY, "view-reveal-symbolic")
                row.entry.connect("icon-press", lambda e, *_: e.set_visibility(not e.get_visibility()))
                row.entry.connect("activate", lambda *_: self._connect(path, row.entry.get_text()))
                box.pack_start(row.entry, False, False, 0)
                GLib.idle_add(row.entry.grab_focus)
            if known:
                forget = Gtk.Button(label="Forget")
                forget.connect("clicked", lambda *_: self._forget(str(net["KnownNetwork"]), net))
                actions.pack_start(forget, False, False, 0)
            if str(net.get("Type")) == "8021x" and not known:
                note = Gtk.Label(label="Enterprise network — set up with iwctl once", xalign=0)
                note.get_style_context().add_class("sub")
                actions.pack_start(note, True, True, 0)
            else:
                go = Gtk.Button(label="Connect")
                go.get_style_context().add_class("primary")
                go.connect("clicked", lambda *_: self._connect(path, row.entry.get_text() if row.entry else None))
                actions.pack_end(go, False, False, 0)
            box.pack_start(actions, False, False, 0)
        row.add(box)
        return row

    def _on_row_activated(self, _lb, row):
        path = getattr(row, "path", None)
        if not path:
            return
        self.expanded = None if self.expanded == path else path
        self.refresh()

    def _connect(self, path, password):
        if password is not None and len(password) < 8:
            self.set_status("Password must be at least 8 characters.", error=True)
            return
        if password:
            self.agent.pending[path] = password
        self.busy = True
        self.set_status("Connecting…")

        def ok():
            self.busy = False
            self.expanded = None
            self.set_status("")
            self.refresh()

        def err(e):
            self.busy = False
            self.agent.pending.pop(path, None)
            name = e.get_dbus_name() or ""
            msg = {
                "net.connman.iwd.Failed": "Couldn't connect — is the password right?",
                "net.connman.iwd.Aborted": "Connection cancelled.",
                "net.connman.iwd.InProgress": "Already connecting…",
                "net.connman.iwd.NotSupported": "This network type isn't supported here.",
            }.get(name, e.get_dbus_message() or name)
            self.set_status(msg, error=True)
            self.refresh()

        self._iface(path, "net.connman.iwd.Network").Connect(reply_handler=ok, error_handler=err, timeout=60)

    def _disconnect(self):
        try:
            self._iface(self.dev_path, "net.connman.iwd.Station").Disconnect()
            self.set_status("")
        except dbus.DBusException as e:
            self.set_status(e.get_dbus_message(), error=True)

    def _forget(self, known_path, net):
        try:
            self._iface(known_path, "net.connman.iwd.KnownNetwork").Forget()
            self.set_status(f"Forgot {net.get('Name', '')}.")
        except dbus.DBusException as e:
            self.set_status(e.get_dbus_message(), error=True)
        self.refresh()

    def _on_power(self, sw, _pspec):
        devs = [p for p, i in self._objects().items() if "net.connman.iwd.Device" in i]
        for p in devs:
            try:
                dbus.Interface(self.bus.get_object(IWD, p), PROPS).Set(
                    "net.connman.iwd.Device", "Powered", dbus.Boolean(sw.get_active()))
            except dbus.DBusException as e:
                self.set_status(e.get_dbus_message(), error=True)
        if sw.get_active():
            GLib.timeout_add(1500, lambda: self.scan() or False)


def toggle_existing():
    """Clicking the bar icon while open closes the menu."""
    try:
        pid = int(open(PIDFILE).read().strip())
        with open(f"/proc/{pid}/cmdline", "rb") as f:
            if b"wifi-menu" in f.read():
                os.kill(pid, signal.SIGTERM)
                return True
    except (OSError, ValueError):
        pass
    return False


def main():
    if toggle_existing():
        return
    with open(PIDFILE, "w") as f:
        f.write(str(os.getpid()))
    DBusGMainLoop(set_as_default=True)
    try:
        gi.require_version("GLibUnix", "2.0")
        from gi.repository import GLibUnix
        GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, Gtk.main_quit)
    except (ValueError, ImportError):
        GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, signal.SIGTERM, Gtk.main_quit)
    win = WifiMenu()
    win.show_all()
    win.current_label.set_visible(bool(win.current_box.get_children()))
    win.current_box.set_visible(bool(win.current_box.get_children()))
    try:
        Gtk.main()
    finally:
        try:
            os.remove(PIDFILE)
        except OSError:
            pass


if __name__ == "__main__":
    sys.exit(main())
