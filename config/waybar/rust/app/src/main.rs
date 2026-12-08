//! sakura-wifi — Windows-style Wi-Fi flyout for waybar, talking to iwd over D-Bus.
//! Rust port of `scripts/wifi-menu.py` (see ../DECISIONS.md).
//!
//! Click the Wi-Fi icon to open; click it again, press Esc or click elsewhere to close.
//! Shows the connected network and everything in range; click a network to connect
//! (asks for the password inline when needed). Toggle Wi-Fi power and rescan in the header.

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "`strength` is the JSON form the recorded cases check; the app calls `signal`"
    )
)]
mod port;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use gtk::prelude::*;
use gtk::{gdk, glib, pango};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use zbus::MatchRule;
use zbus::blocking::{Connection, MessageIterator, Proxy, fdo::ObjectManagerProxy};
use zbus::message::Type as MsgType;
use zbus::zvariant::{ObjectPath, OwnedObjectPath, OwnedValue, Value};

const IWD: &str = "net.connman.iwd";
const DEVICE: &str = "net.connman.iwd.Device";
const STATION: &str = "net.connman.iwd.Station";
const NETWORK: &str = "net.connman.iwd.Network";
const KNOWN: &str = "net.connman.iwd.KnownNetwork";
const PROPS: &str = "org.freedesktop.DBus.Properties";
const AGENT_PATH: &str = "/wifimenu/agent";
const LOCK: &str = "󰌾";
const RESCAN: &str = "󰑐";

/// Uses the theme's colour names (@mist, @slate, @sakura, ...): `palette()` is loaded first.
const CSS: &str = r#"
* { font-family: "Adwaita Sans", "JetBrainsMono Nerd Font Propo", sans-serif;
    font-size: 13px; color: @slate; }
window { background: transparent; }
#panel { background: alpha(@mist, 0.80); border: 1px solid alpha(@slate, 0.18);
         border-radius: 16px; padding: 14px;
         backdrop-filter: blur(12px); }
#title { font-size: 15px; font-weight: 700; }
#section { font-size: 11px; font-weight: 700; color: @steel; margin: 12px 4px 4px 4px; }
#status { font-size: 11px; color: @steel; margin-top: 8px; }
#status.error { color: @sun; }
.icon { font-family: "JetBrainsMono Nerd Font Propo"; font-size: 18px; color: @bird; }
.lock { font-family: "JetBrainsMono Nerd Font Propo"; font-size: 12px; color: @steel; }
.sub  { font-size: 11px; color: @steel; font-weight: 400; }
.name { font-weight: 600; }
list, list > row { background: transparent; }
list > row { border-radius: 10px; padding: 0; }
list > row:hover { background: alpha(@sakura, 0.20); }
list > row:selected { background: alpha(@sakura, 0.28); }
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
        border-radius: 8px; padding: 4px 8px; box-shadow: none; outline: none; }
entry:focus-within { border-color: @sakura-dk; }
switch { border-radius: 12px; background: @haze; border: none; }
switch:checked { background: @sakura-dk; }
switch > slider { border-radius: 12px; background: #ffffff; border: none; box-shadow: none; }
switch > image { opacity: 0; }
scrollbar { background: transparent; }
scrollbar slider { background: alpha(@slate, 0.25); min-width: 4px; border-radius: 4px; }
"#;

/// The current theme's colours: sakura-themes/current/colors.css (none if no theme is installed:
/// GTK's own colours, the panel still opens).
fn palette() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    std::fs::read_to_string(format!("{home}/.config/sakura-themes/current/colors.css"))
        .unwrap_or_default()
}

type Props = HashMap<String, OwnedValue>;
type Objects = HashMap<String, HashMap<String, Props>>;

fn prop_bool(p: &Props, key: &str) -> bool {
    matches!(p.get(key).map(|v| &**v), Some(Value::Bool(true)))
}

fn prop_str(p: &Props, key: &str) -> Option<String> {
    match p.get(key).map(|v| &**v) {
        Some(Value::Str(s)) => Some(s.to_string()),
        Some(Value::ObjectPath(o)) => Some(o.to_string()),
        _ => None,
    }
}

/// Python shows `e.get_dbus_message()`, falling back to the error name.
fn err_text(e: &zbus::Error) -> String {
    match e {
        zbus::Error::MethodError(name, msg, _) => msg.clone().unwrap_or_else(|| name.to_string()),
        other => other.to_string(),
    }
}

fn err_name(e: &zbus::Error) -> String {
    match e {
        zbus::Error::MethodError(name, _, _) => name.to_string(),
        _ => String::new(),
    }
}

/// Python's `str.capitalize()`: first character upper, the rest lower.
fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase()
            .chain(chars.flat_map(char::to_lowercase))
            .collect()
    })
}

struct Net {
    path: String,
    name: String,
    kind: String,
    known: Option<String>,
    signal: Option<i16>,
}

impl Net {
    fn new(path: &str, p: &Props, signal: Option<i16>) -> Self {
        Self {
            path: path.to_owned(),
            name: prop_str(p, "Name").unwrap_or_else(|| "?".into()),
            kind: prop_str(p, "Type").unwrap_or_default(),
            known: prop_str(p, "KnownNetwork").filter(|k| !k.is_empty()),
            signal,
        }
    }
}

// ---------- iwd agent: hands iwd the password typed in the row ----------

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "net.connman.iwd.Agent.Error")]
enum AgentError {
    #[zbus(error)]
    ZBus(zbus::Error),
    Canceled(String),
}

struct Agent {
    pending: Arc<Mutex<HashMap<String, String>>>,
}

#[zbus::interface(name = "net.connman.iwd.Agent")]
impl Agent {
    fn request_passphrase(&self, network: OwnedObjectPath) -> Result<String, AgentError> {
        self.pending
            .lock()
            .ok()
            .and_then(|mut p| p.remove(network.as_str()))
            .ok_or_else(|| AgentError::Canceled("No passphrase".into()))
    }

    fn release(&self) {}

    fn cancel(&self, _reason: String) {}
}

// ---------- D-Bus helpers ----------

struct Iwd {
    conn: Connection,
    pending: Arc<Mutex<HashMap<String, String>>>,
}

impl Iwd {
    fn new(conn: Connection) -> Self {
        let pending = Arc::new(Mutex::new(HashMap::new()));
        let agent = Agent {
            pending: Arc::clone(&pending),
        };
        // Like the Python: without an agent, only saved/open networks connect.
        if conn.object_server().at(AGENT_PATH, agent).is_ok() {
            let path = ObjectPath::from_static_str_unchecked(AGENT_PATH);
            let _ = Proxy::new(
                &conn,
                IWD,
                "/net/connman/iwd",
                "net.connman.iwd.AgentManager",
            )
            .and_then(|p| p.call::<_, _, ()>("RegisterAgent", &(path,)));
        }
        Self { conn, pending }
    }

    fn proxy<'a>(&self, path: &'a str, iface: &'a str) -> zbus::Result<Proxy<'a>> {
        Proxy::new(&self.conn, IWD, path, iface)
    }

    fn objects(&self) -> zbus::Result<Objects> {
        let om = ObjectManagerProxy::builder(&self.conn)
            .destination(IWD)?
            .path("/")?
            .build()?;
        Ok(om
            .get_managed_objects()?
            .into_iter()
            .map(|(path, ifaces)| {
                let ifaces = ifaces
                    .into_iter()
                    .map(|(i, p)| (i.to_string(), p))
                    .collect();
                (path.to_string(), ifaces)
            })
            .collect())
    }

    fn call0(&self, path: &str, iface: &str, method: &str) -> zbus::Result<()> {
        self.proxy(path, iface)?.call(method, &())
    }
}

/// Every signal iwd sends (property changes, networks appearing/vanishing) means "redraw".
fn watch_signals(conn: Connection, tx: mpsc::Sender<Event>) -> zbus::Result<()> {
    let rule = MatchRule::builder()
        .msg_type(MsgType::Signal)
        .sender(IWD)?
        .build();
    for msg in MessageIterator::for_match_rule(rule, &conn, None)? {
        if msg.is_ok() && tx.send(Event::Changed).is_err() {
            break;
        }
    }
    Ok(())
}

enum Event {
    Changed,
    Connected(String, Result<(), (String, String)>),
}

// ---------- the flyout ----------

struct Ui {
    iwd: Iwd,
    tx: mpsc::Sender<Event>,
    power: gtk::Switch,
    syncing: Cell<bool>,
    rescan: gtk::Button,
    current_label: gtk::Label,
    current_box: gtk::Box,
    list: gtk::ListBox,
    status: gtk::Label,
    rows: RefCell<Vec<Option<String>>>,
    entry: RefCell<Option<gtk::PasswordEntry>>,
    expanded: RefCell<Option<String>>,
    dev_path: RefCell<Option<String>>,
    busy: Cell<bool>,
    scanning: Cell<bool>,
}

fn label(text: &str, classes: &[&str]) -> gtk::Label {
    let l = gtk::Label::new(Some(text));
    l.set_xalign(0.0);
    for c in classes {
        l.add_css_class(c);
    }
    l
}

fn named(text: &str, name: &str) -> gtk::Label {
    let l = label(text, &[]);
    l.set_widget_name(name);
    l
}

impl Ui {
    fn build(window: &gtk::Window, iwd: Iwd, tx: mpsc::Sender<Event>) -> Rc<Self> {
        let panel = gtk::Box::new(gtk::Orientation::Vertical, 0);
        panel.set_widget_name("panel");
        panel.set_size_request(340, -1);
        window.set_child(Some(&panel));

        let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let title = named("Wi-Fi", "title");
        title.set_hexpand(true);
        head.append(&title);
        let rescan = gtk::Button::with_label(RESCAN);
        rescan.add_css_class("flat");
        rescan.set_tooltip_text(Some("Rescan"));
        head.append(&rescan);
        let power = gtk::Switch::new();
        power.set_valign(gtk::Align::Center);
        head.append(&power);
        panel.append(&head);

        let current_label = named("CONNECTED", "section");
        panel.append(&current_label);
        let current_box = gtk::Box::new(gtk::Orientation::Vertical, 0);
        current_box.set_widget_name("current");
        panel.append(&current_box);

        panel.append(&named("AVAILABLE NETWORKS", "section"));
        let scroller = gtk::ScrolledWindow::new();
        scroller.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        scroller.set_propagate_natural_height(true);
        scroller.set_max_content_height(380);
        scroller.set_vexpand(true);
        let list = gtk::ListBox::new();
        list.set_selection_mode(gtk::SelectionMode::None);
        list.set_activate_on_single_click(true);
        scroller.set_child(Some(&list));
        panel.append(&scroller);

        let status = named("", "status");
        status.set_wrap(true);
        panel.append(&status);

        let ui = Rc::new(Self {
            iwd,
            tx,
            power,
            syncing: Cell::new(false),
            rescan,
            current_label,
            current_box,
            list,
            status,
            rows: RefCell::new(Vec::new()),
            entry: RefCell::new(None),
            expanded: RefCell::new(None),
            dev_path: RefCell::new(None),
            busy: Cell::new(false),
            scanning: Cell::new(false),
        });

        let u = Rc::clone(&ui);
        ui.rescan.connect_clicked(move |_| u.scan());
        let u = Rc::clone(&ui);
        ui.power
            .connect_active_notify(move |sw| u.on_power(sw.is_active()));
        let u = Rc::clone(&ui);
        ui.list
            .connect_row_activated(move |_, row| u.on_row_activated(row));
        ui
    }

    fn set_status(&self, text: &str, error: bool) {
        self.status.set_text(text);
        if error {
            self.status.add_css_class("error");
        } else {
            self.status.remove_css_class("error");
        }
    }

    fn scan(&self) {
        if let Some(dev) = self.dev_path.borrow().as_deref() {
            let _ = self.iwd.call0(dev, STATION, "Scan"); // already scanning / busy
        }
    }

    /// Mirrors the Python's reaction to a `Scanning` property change.
    fn note_scanning(&self, scanning: bool) {
        self.rescan.set_sensitive(!scanning);
        if scanning != self.scanning.replace(scanning) {
            if scanning {
                self.set_status("Scanning…", false);
            } else if !self.busy.get() {
                self.set_status("", false);
            }
        }
    }

    fn typing(&self) -> bool {
        self.entry
            .borrow()
            .as_ref()
            .is_some_and(|e| !e.text().is_empty())
    }

    fn refresh(self: &Rc<Self>) {
        if self.expanded.borrow().is_some() && self.typing() {
            return; // don't wipe a half-typed password
        }
        let objs = match self.iwd.objects() {
            Ok(o) => o,
            Err(e) => {
                self.set_status(&format!("Can't reach iwd: {}", err_text(&e)), true);
                return;
            }
        };

        let mut devs: Vec<&String> = objs
            .iter()
            .filter(|(_, i)| i.contains_key(DEVICE))
            .map(|(p, _)| p)
            .collect();
        devs.sort();
        let dev = devs.first().map(|d| d.to_string());
        let powered = dev
            .as_ref()
            .is_some_and(|d| prop_bool(&objs[d][DEVICE], "Powered"));
        let station_path = dev.clone().filter(|d| objs[d].contains_key(STATION));
        self.dev_path.replace(station_path.clone());
        self.syncing.set(true);
        self.power.set_active(powered);
        self.syncing.set(false);
        self.power.set_sensitive(dev.is_some());

        while let Some(child) = self.current_box.first_child() {
            self.current_box.remove(&child);
        }
        self.list.remove_all();
        self.rows.borrow_mut().clear();
        self.entry.replace(None);

        if dev.is_none() {
            self.set_status("No Wi-Fi adapter found.", true);
        }
        let Some(st_path) = station_path else {
            self.current_label.set_visible(false);
            self.current_box.set_visible(false);
            if dev.is_some() && !powered {
                self.placeholder("Wi-Fi is turned off");
            }
            return;
        };

        let station = &objs[&st_path][STATION];
        let connected = prop_str(station, "ConnectedNetwork").filter(|c| !c.is_empty());
        let state = prop_str(station, "State").unwrap_or_default();
        let scanning = prop_bool(station, "Scanning");
        self.note_scanning(scanning);
        let ordered: Vec<(OwnedObjectPath, i16)> = self
            .iwd
            .proxy(&st_path, STATION)
            .and_then(|p| p.call("GetOrderedNetworks", &()))
            .unwrap_or_default();
        let signals: HashMap<String, i16> =
            ordered.iter().map(|(p, s)| (p.to_string(), *s)).collect();
        let network = |path: &str| objs.get(path).and_then(|i| i.get(NETWORK));

        let mut shown_current = false;
        if let Some(c) = connected.as_deref()
            && let Some(props) = network(c)
        {
            let net = Net::new(c, props, signals.get(c).copied());
            self.current_box.append(&self.current_row(&net, &state));
            shown_current = true;
        }
        self.current_label.set_visible(shown_current);
        self.current_box.set_visible(shown_current);

        let mut any = false;
        for (path, sig) in &ordered {
            let path = path.as_str();
            if Some(path) == connected.as_deref() {
                continue;
            }
            if let Some(props) = network(path) {
                let row = self.net_row(&Net::new(path, props, Some(*sig)));
                self.list.append(&row);
                self.rows.borrow_mut().push(Some(path.to_owned()));
                any = true;
            }
        }
        if !any {
            self.placeholder(if scanning {
                "Searching for networks…"
            } else {
                "No other networks found"
            });
        }
    }

    fn placeholder(&self, text: &str) {
        let row = gtk::ListBoxRow::new();
        row.set_activatable(false);
        row.set_child(Some(&label(text, &["sub", "netrow"])));
        self.list.append(&row);
        self.rows.borrow_mut().push(None);
    }

    fn labels(net: &Net, extra: Option<&str>) -> gtk::Box {
        let (pct, icon) = match net.signal {
            Some(s) => {
                let (pct, icon) = port::signal(f64::from(s));
                (Some(pct), icon)
            }
            None => (None, port::BARS[4]),
        };
        let secured = net.kind != "open";
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        row.append(&label(icon, &["icon"]));
        let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
        col.set_hexpand(true);
        let top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let name = label(&net.name, &["name"]);
        name.set_ellipsize(pango::EllipsizeMode::End);
        name.set_max_width_chars(24);
        top.append(&name);
        if secured {
            top.append(&label(LOCK, &["lock"]));
        }
        col.append(&top);
        let mut parts: Vec<String> = extra.map(str::to_owned).into_iter().collect();
        parts.push(if secured { "Secured" } else { "Open" }.into());
        if let Some(p) = pct {
            parts.push(format!("{p}%"));
        }
        col.append(&label(&parts.join(" · "), &["sub"]));
        row.append(&col);
        row
    }

    fn current_row(self: &Rc<Self>, net: &Net, state: &str) -> gtk::Box {
        let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
        outer.add_css_class("netrow");
        let text = match state {
            "connected" => "Connected".to_owned(),
            "connecting" => "Connecting…".to_owned(),
            "roaming" => "Roaming…".to_owned(),
            other => capitalize(other),
        };
        let row = Self::labels(net, Some(&text));
        let btn = gtk::Button::with_label("Disconnect");
        btn.set_valign(gtk::Align::Center);
        let u = Rc::clone(self);
        btn.connect_clicked(move |_| u.disconnect());
        row.append(&btn);
        outer.append(&row);
        outer
    }

    fn net_row(self: &Rc<Self>, net: &Net) -> gtk::ListBoxRow {
        let row = gtk::ListBoxRow::new();
        let known = net.known.is_some();
        let body = gtk::Box::new(gtk::Orientation::Vertical, 8);
        body.add_css_class("netrow");
        body.append(&Self::labels(net, known.then_some("Saved")));

        if self.expanded.borrow().as_deref() == Some(net.path.as_str()) {
            let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
            let entry = (net.kind == "psk" && !known).then(|| {
                let e = gtk::PasswordEntry::new();
                e.set_placeholder_text(Some("Password"));
                e.set_show_peek_icon(true);
                let (u, path) = (Rc::clone(self), net.path.clone());
                e.connect_activate(move |e| u.connect(&path, Some(e.text().to_string())));
                body.append(&e);
                let focus = e.clone();
                glib::idle_add_local_once(move || {
                    focus.grab_focus();
                });
                self.entry.replace(Some(e.clone()));
                e
            });
            if let Some(known_path) = net.known.clone() {
                let forget = gtk::Button::with_label("Forget");
                let (u, name) = (Rc::clone(self), net.name.clone());
                forget.connect_clicked(move |_| u.forget(&known_path, &name));
                actions.append(&forget);
            }
            if net.kind == "8021x" && !known {
                let note = label("Enterprise network — set up with iwctl once", &["sub"]);
                note.set_hexpand(true);
                note.set_wrap(true);
                actions.append(&note);
            } else {
                let go = gtk::Button::with_label("Connect");
                go.add_css_class("primary");
                go.set_hexpand(true);
                go.set_halign(gtk::Align::End);
                let (u, path) = (Rc::clone(self), net.path.clone());
                go.connect_clicked(move |_| {
                    u.connect(&path, entry.as_ref().map(|e| e.text().to_string()))
                });
                actions.append(&go);
            }
            body.append(&actions);
        }
        row.set_child(Some(&body));
        row
    }

    fn on_row_activated(self: &Rc<Self>, row: &gtk::ListBoxRow) {
        let path = usize::try_from(row.index())
            .ok()
            .and_then(|i| self.rows.borrow().get(i).cloned().flatten());
        let Some(path) = path else { return };
        let was_open = self.expanded.borrow().as_deref() == Some(path.as_str());
        self.expanded
            .replace(if was_open { None } else { Some(path) });
        self.refresh();
    }

    fn connect(&self, path: &str, password: Option<String>) {
        if password.as_ref().is_some_and(|p| p.chars().count() < 8) {
            self.set_status("Password must be at least 8 characters.", true);
            return;
        }
        if let Some(pw) = password.filter(|p| !p.is_empty())
            && let Ok(mut pending) = self.iwd.pending.lock()
        {
            pending.insert(path.to_owned(), pw);
        }
        self.busy.set(true);
        self.set_status("Connecting…", false);
        let (conn, tx, path) = (self.iwd.conn.clone(), self.tx.clone(), path.to_owned());
        std::thread::spawn(move || {
            let result = Proxy::new(&conn, IWD, path.as_str(), NETWORK)
                .and_then(|p| p.call::<_, _, ()>("Connect", &()))
                .map_err(|e| (err_name(&e), err_text(&e)));
            let _ = tx.send(Event::Connected(path, result));
        });
    }

    fn on_connected(self: &Rc<Self>, path: &str, result: Result<(), (String, String)>) {
        self.busy.set(false);
        match result {
            Ok(()) => {
                self.expanded.replace(None);
                self.set_status("", false);
            }
            Err((name, text)) => {
                if let Ok(mut pending) = self.iwd.pending.lock() {
                    pending.remove(path);
                }
                let msg = match name.as_str() {
                    "net.connman.iwd.Failed" => "Couldn't connect — is the password right?",
                    "net.connman.iwd.Aborted" => "Connection cancelled.",
                    "net.connman.iwd.InProgress" => "Already connecting…",
                    "net.connman.iwd.NotSupported" => "This network type isn't supported here.",
                    _ => text.as_str(),
                };
                self.set_status(msg, true);
            }
        }
        self.refresh();
    }

    fn disconnect(&self) {
        let Some(dev) = self.dev_path.borrow().clone() else {
            return;
        };
        match self.iwd.call0(&dev, STATION, "Disconnect") {
            Ok(()) => self.set_status("", false),
            Err(e) => self.set_status(&err_text(&e), true),
        }
    }

    fn forget(self: &Rc<Self>, known_path: &str, name: &str) {
        match self.iwd.call0(known_path, KNOWN, "Forget") {
            Ok(()) => self.set_status(&format!("Forgot {name}."), false),
            Err(e) => self.set_status(&err_text(&e), true),
        }
        self.refresh();
    }

    fn on_power(self: &Rc<Self>, on: bool) {
        if self.syncing.get() {
            return;
        }
        let devs: Vec<String> = self
            .iwd
            .objects()
            .map(|o| {
                o.into_iter()
                    .filter(|(_, i)| i.contains_key(DEVICE))
                    .map(|(p, _)| p)
                    .collect()
            })
            .unwrap_or_default();
        for dev in devs {
            let set = self
                .iwd
                .proxy(&dev, PROPS)
                .and_then(|p| p.call::<_, _, ()>("Set", &(DEVICE, "Powered", Value::from(on))));
            if let Err(e) = set {
                self.set_status(&err_text(&e), true);
            }
        }
        if on {
            let u = Rc::clone(self);
            glib::timeout_add_local_once(Duration::from_millis(1500), move || u.scan());
        }
    }
}

// ---------- window, toggle, main ----------

fn setup_window(window: &gtk::Window, main_loop: &glib::MainLoop) {
    window.init_layer_shell();
    window.set_namespace(Some("wifi-menu"));
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Right, true);
    window.set_margin(Edge::Top, 6);
    window.set_margin(Edge::Right, 10);
    window.set_keyboard_mode(KeyboardMode::OnDemand);

    let keys = gtk::EventControllerKey::new();
    let ml = main_loop.clone();
    keys.connect_key_pressed(move |_, key, _, _| {
        if key == gdk::Key::Escape {
            ml.quit();
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    window.add_controller(keys);

    // Clicking elsewhere closes the flyout; the short delay lets our own popups settle.
    let ml = main_loop.clone();
    window.connect_is_active_notify(move |w| {
        if !w.is_active() {
            let (w, ml) = (w.clone(), ml.clone());
            glib::timeout_add_local_once(Duration::from_millis(150), move || {
                if !w.is_active() {
                    ml.quit();
                }
            });
        }
    });
    let ml = main_loop.clone();
    window.connect_close_request(move |_| {
        ml.quit();
        glib::Propagation::Proceed
    });
}

fn pidfile() -> PathBuf {
    let dir =
        std::env::var_os("XDG_RUNTIME_DIR").map_or_else(|| PathBuf::from("/tmp"), PathBuf::from);
    dir.join("wifi-menu.pid")
}

/// Clicking the bar icon while open closes the menu (the Python or the Rust one).
fn toggle_existing(pidfile: &Path) -> bool {
    let Some(pid) = std::fs::read_to_string(pidfile)
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok())
    else {
        return false;
    };
    let Ok(cmdline) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    let ours = |needle: &[u8]| cmdline.windows(needle.len()).any(|w| w == needle);
    if !(ours(b"wifi-menu") || ours(b"sakura-wifi")) {
        return false;
    }
    std::process::Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .status()
        .is_ok_and(|s| s.success())
}

fn main() -> glib::ExitCode {
    let pidfile = pidfile();
    if toggle_existing(&pidfile) {
        return glib::ExitCode::SUCCESS;
    }
    let _ = std::fs::write(&pidfile, std::process::id().to_string());
    let code = run();
    let _ = std::fs::remove_file(&pidfile);
    code
}

fn run() -> glib::ExitCode {
    if let Err(e) = gtk::init() {
        eprintln!("sakura-wifi: {e}");
        return glib::ExitCode::FAILURE;
    }
    let conn = match Connection::system() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("sakura-wifi: can't reach the system bus: {e}");
            return glib::ExitCode::FAILURE;
        }
    };
    let Some(display) = gdk::Display::default() else {
        eprintln!("sakura-wifi: no display");
        return glib::ExitCode::FAILURE;
    };
    let css = gtk::CssProvider::new();
    css.load_from_string(&(palette() + CSS));
    gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_USER);

    let main_loop = glib::MainLoop::new(None, false);
    let (tx, rx) = mpsc::channel();
    {
        let (conn, tx) = (conn.clone(), tx.clone());
        std::thread::spawn(move || watch_signals(conn, tx));
    }

    let window = gtk::Window::new();
    setup_window(&window, &main_loop);
    let ui = Ui::build(&window, Iwd::new(conn), tx);

    let u = Rc::clone(&ui);
    glib::timeout_add_local(Duration::from_millis(60), move || {
        let mut changed = false;
        while let Ok(event) = rx.try_recv() {
            match event {
                Event::Changed => changed = true,
                Event::Connected(path, result) => u.on_connected(&path, result),
            }
        }
        if changed {
            u.refresh();
        }
        glib::ControlFlow::Continue
    });

    let ml = main_loop.clone();
    glib::unix_signal_add_local_once(15, move || ml.quit()); // SIGTERM from a second click

    ui.refresh();
    ui.scan();
    window.present();
    main_loop.run();
    glib::ExitCode::SUCCESS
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

    #[test]
    fn match_the_python() {
        replay(include_str!("../port-cases.jsonl"), |f, a| match f {
            "strength" => Some(port::strength(f64_arg(a.first()?)?)),
            _ => None,
        });
    }
}
