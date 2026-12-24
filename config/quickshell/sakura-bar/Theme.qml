pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io

// Colours come from the current theme's colors.css (the same file waybar, kitty and the dock read),
// the shape of the pills from its bar.json. `sakura-theme` calls `qs -c sakura-bar ipc call theme reload`.
Singleton {
    id: root
    readonly property string dir: Quickshell.env("HOME") + "/.config/sakura-themes/current/"

    property color mist: "#f2f2f0"
    property color cloud: "#e3e8ee"
    property color haze: "#c5ced8"
    property color off: "#98a6b5"
    property color steel: "#697f90"
    property color slate: "#3d495b"
    property color sakura: "#f4a7b9"
    property color sakuraDk: "#d9758f"
    property color accentText: "#b85a74"
    property color branch: "#5c5f86"
    property color bird: "#5f8f96"
    property color sun: "#e8876c"
    property color amber: "#c98a4b"
    property color leaf: "#5f8f74"

    property real radius: 14
    property real bgAlpha: 0.82
    property string borderRole: "slate"
    property real borderAlpha: 0.18
    property real borderWidth: 1
    property string underlineRole: ""
    property string glowRole: ""
    property real glowAlpha: 0
    property real shadowAlpha: 0.22
    property real hpad: 12
    property real wsRadius: 10

    readonly property string iconFont: "JetBrainsMono Nerd Font Propo"
    readonly property string textFont: "Adwaita Sans"

    readonly property var roles: ["mist", "cloud", "haze", "off", "steel", "slate", "sakura", "sakuraDk", "accentText",
                                  "branch", "bird", "sun", "amber", "leaf"]

    function c(role) { return role ? root[role] : "transparent" }     // colour by role name (bar.json)
    function glyph(cp) { return String.fromCodePoint(cp) }
    function pick(list, pct) { return list[Math.min(list.length - 1, Math.floor(pct * list.length / 101))] }

    function parseColors(text) {
        const re = /@define-color\s+([\w-]+)\s+([^;]+);/g
        let m
        while ((m = re.exec(text)) !== null) {
            const key = m[1].replace(/-(\w)/g, (s, c) => c.toUpperCase())
            if (roles.indexOf(key) < 0) continue
            root[key] = m[2].trim()
        }
    }

    function parseDesign(text) {
        let d
        try { d = JSON.parse(text) } catch (e) { return }
        radius = d.radius ?? 14
        bgAlpha = d.bgAlpha ?? 0.82
        borderRole = d.borderRole ?? ""
        borderAlpha = d.borderAlpha ?? 0.18
        borderWidth = d.borderWidth ?? 1
        underlineRole = d.underlineRole ?? ""
        glowRole = d.glowRole ?? ""
        glowAlpha = d.glowAlpha ?? 0
        shadowAlpha = d.shadowAlpha ?? 0
        hpad = d.hpad ?? 12
        wsRadius = d.wsRadius ?? 10
    }

    function reload() {
        colorsFile.reload()
        designFile.reload()
    }

    FileView { id: colorsFile; path: root.dir + "colors.css"; onLoaded: root.parseColors(text()) }
    FileView { id: designFile; path: root.dir + "bar.json"; onLoaded: root.parseDesign(text()) }
}
