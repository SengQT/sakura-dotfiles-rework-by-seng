import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Hyprland
import Quickshell.Widgets
import Quickshell.Services.Mpris
import Quickshell.Services.SystemTray
import Quickshell.Services.UPower

PanelWindow {
    id: win
    required property var modelData
    screen: modelData

    readonly property string home: Quickshell.env("HOME")
    function g(cp) { return String.fromCodePoint(cp) }
    function pick(list, pct) { return list[Math.min(list.length - 1, Math.floor(pct * list.length / 101))] }
    function run(cmd) { Quickshell.execDetached(cmd) }
    function hypr(arg) { run(["hyprctl", "dispatch", arg]) }
    function dur(s) {
        const h = Math.floor(s / 3600), m = Math.round(s % 3600 / 60)
        return (h ? h + (h === 1 ? " hour " : " hours ") : "") + (m ? m + (m === 1 ? " min" : " mins") : "")
    }

    anchors { top: true; left: true; right: true }
    margins { top: 6; left: 10; right: 10 }
    implicitHeight: 38
    color: "transparent"
    WlrLayershell.namespace: "sakura-bar"

    // ================= left =================
    RowLayout {
        anchors { left: parent.left; top: parent.top; topMargin: 2 }
        spacing: 6

        Pill {
            id: launcher
            hpad: 13
            tip: "Open apps (Super+R)"
            onClicked: win.run(["bash", "-c", "pkill wofi || ~/.config/wofi/drun.sh"])
            Text {
                text: "✿"
                color: launcher.hovering ? Theme.mist : Theme.sakuraDk
                font.pixelSize: 20
                font.family: Theme.textFont
            }
        }

        Pill {
            hpad: 4
            spacing: 0
            onWheel: d => win.hypr('hl.dsp.focus({ workspace = "e' + (d > 0 ? "-1" : "+1") + '" })')
            Repeater {
                model: 9
                delegate: Rectangle {
                    id: ws
                    required property int index
                    readonly property int n: index + 1
                    readonly property bool active: Hyprland.focusedWorkspace?.id === n
                    readonly property bool occupied: Hyprland.workspaces.values.some(w => w.id === n)
                    visible: active || occupied
                    Layout.preferredWidth: active ? 36 : 22
                    Layout.preferredHeight: 20
                    Layout.margins: 2
                    radius: Theme.wsRadius
                    color: active ? Theme.sakura : wsHover.hovered ? Theme.cloud : "transparent"
                    Behavior on Layout.preferredWidth { NumberAnimation { duration: 250; easing.type: Easing.OutCubic } }
                    Rectangle {
                        visible: ws.occupied && !ws.active
                        anchors { left: parent.left; right: parent.right; bottom: parent.bottom; leftMargin: 3; rightMargin: 3 }
                        height: 2
                        color: Qt.alpha(Theme.sakura, 0.7)
                    }
                    Text {
                        anchors.centerIn: parent
                        text: ws.n
                        color: ws.active || wsHover.hovered ? Theme.slate : Theme.steel
                        font.family: Theme.textFont
                        font.pixelSize: 13
                        font.weight: Font.DemiBold
                    }
                    HoverHandler { id: wsHover }
                    MouseArea { anchors.fill: parent; onClicked: win.hypr("hl.dsp.focus({ workspace = " + ws.n + " })") }
                }
            }
        }

        Pill {
            readonly property string app: ToplevelManager.activeToplevel?.appId ?? ""
            plain: app === ""
            hoverable: app !== ""
            Text {
                text: parent.parent.app === "" ? "Desktop" : (parent.parent.app.length > 30 ? parent.parent.app.slice(0, 29) + "…" : parent.parent.app)
                color: Theme.steel
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
                font.italic: true
            }
        }
    }

    // ================= centre =================
    RowLayout {
        anchors { horizontalCenter: parent.horizontalCenter; top: parent.top; topMargin: 2 }
        spacing: 6

        Pill {
            id: music
            readonly property var player: Mpris.players.values.find(p => p.isPlaying) ?? Mpris.players.values[0] ?? null
            readonly property string title: player?.trackTitle ?? ""
            visible: player !== null && title !== ""
            hpad: 14
            tip: title + "\n" + (player?.trackArtist ?? "") + "\n\nClick: play/pause · Right-click: next · Middle-click: previous\nScroll: volume"
            onClicked: b => {
                if (!player) return
                if (b === Qt.RightButton) player.next()
                else if (b === Qt.MiddleButton) player.previous()
                else player.togglePlaying()
            }
            onWheel: d => win.run(["swayosd-client", "--output-volume", d > 0 ? "raise" : "lower"])
            Text {
                text: music.player?.isPlaying ? "󰎈" : "󰏤"
                color: music.player?.isPlaying ? Theme.sakuraDk : Theme.steel
                font.family: Theme.iconFont
                font.pixelSize: 17
            }
            Text {
                text: music.title.length > 42 ? music.title.slice(0, 41) + "…" : music.title
                color: music.player?.isPlaying ? Theme.sakuraDk : Theme.steel
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
        }

        Pill {
            hpad: 14
            tip: "Notifications\nClick: open · Right-click: Do Not Disturb"
            onClicked: b => win.run(["swaync-client", b === Qt.RightButton ? "-d" : "-t", "-sw"])
            Text {
                readonly property bool dnd: Sys.bell.indexOf("dnd") === 0
                text: dnd ? "󰂛" : Sys.bell.indexOf("notification") >= 0 ? "󱅫" : "󰂚"
                color: dnd ? Theme.haze : Sys.bell.indexOf("notification") >= 0 ? Theme.sakuraDk : Theme.steel
                font.family: Theme.iconFont
                font.pixelSize: 20
            }
        }
    }

    // ================= right =================
    RowLayout {
        anchors { right: parent.right; top: parent.top; topMargin: 2 }
        spacing: 6

        Pill {
            tip: Sys.langTip
            onClicked: b => { if (b === Qt.RightButton) win.run(["fcitx5-configtool"]); else Sys.toggleLang() }
            Text {
                text: Sys.langText
                color: Sys.langClass === "zh" ? Theme.branch : Theme.sakuraDk
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
                Layout.minimumWidth: 18
                horizontalAlignment: Text.AlignHCenter
            }
        }

        Pill {
            visible: SystemTray.items.values.length > 0
            hpad: 10
            hoverable: false
            spacing: 8
            Repeater {
                model: SystemTray.items
                delegate: Item {
                    id: trayItem
                    required property var modelData
                    implicitWidth: 16; implicitHeight: 16
                    IconImage { anchors.fill: parent; source: trayItem.modelData.icon }
                    QsMenuAnchor {
                        id: trayMenu
                        menu: trayItem.modelData.menu
                        anchor.item: trayItem
                        anchor.edges: Edges.Bottom
                        anchor.gravity: Edges.Bottom
                        anchor.rect.height: trayItem.height + 12
                    }
                    MouseArea {
                        anchors.fill: parent
                        acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                        onClicked: b => {
                            const it = trayItem.modelData
                            if (b === Qt.MiddleButton) it.secondaryActivate()
                            else if (b === Qt.RightButton || it.onlyMenu) { if (it.hasMenu) trayMenu.open() }
                            else it.activate()
                        }
                    }
                }
            }
        }

        Pill {
            hpad: 6
            hoverable: false
            spacing: 2

            IconItem {
                id: speaker
                icon: Sys.muted ? win.g(0xF0E08) : win.pick(["󰕿", "󰖀", "󰕾"], Sys.volume)
                label: Sys.muted ? "" : Sys.volume + "%"
                color: Sys.muted ? Theme.off : Theme.branch
                tipEnabled: false
                onClicked: b => { if (b === Qt.RightButton) Sys.toggleMute(); else win.run(["pavucontrol"]) }
                onWheel: d => win.run(["swayosd-client", "--output-volume", d > 0 ? "raise" : "lower"])
            }
            IconItem {
                id: mic
                icon: win.g(Sys.micMuted ? 0xF036D : 0xF036C)
                color: Sys.micMuted ? Theme.off : Theme.sakuraDk
                tipEnabled: false
                onClicked: Sys.toggleMicMute()
                onWheel: d => win.run(["swayosd-client", "--input-volume", d > 0 ? "raise" : "lower"])
            }
            IconItem {
                id: light
                icon: win.pick(["󰃚", "󰃛", "󰃜", "󰃝", "󰃞", "󰃟", "󰃠"], Sys.brightness)
                label: Sys.brightness + "%"
                color: Theme.amber
                tipEnabled: false
                onWheel: d => Sys.setBrightness(Sys.brightness + (d > 0 ? 5 : -5))
            }
            IconItem {
                icon: Sys.netKind === "wifi" ? win.pick(["󰤯", "󰤟", "󰤢", "󰤥", "󰤨"], Sys.netSignal)
                    : Sys.netKind === "eth" ? win.g(0xF0200) : win.g(0xF092E)
                color: Sys.netKind === "off" ? Theme.off : Theme.bird
                tip: Sys.netKind === "wifi" ? "Wi-Fi: " + Sys.netName + " (" + Sys.netSignal + "%)\nClick: networks · Right-click: iwctl"
                    : Sys.netKind === "eth" ? "Wired: " + Sys.netName : "Not connected\nClick: networks"
                onClicked: b => {
                    if (b === Qt.RightButton) win.run(["kitty", "--title", "wifi", "-e", "iwctl"])
                    else win.run([win.home + "/.local/bin/sakura-run", "wifi"])
                }
            }
            IconItem {
                readonly property bool on: Sys.btAdapter?.enabled ?? false
                readonly property int n: Sys.btConnected.length
                icon: win.g(!on ? 0xF00B2 : n > 0 ? 0xF00B1 : 0xF00AF)
                label: n > 0 ? "" + n : ""
                color: !on ? Theme.off : n > 0 ? Theme.bird : Theme.branch
                tip: !on ? "Bluetooth is off\nRight-click: turn on"
                    : (n > 0 ? "Connected:\n" + Sys.btConnected.map(d => "  " + d.name).join("\n") + "\n" : "Bluetooth: on\n") + "Click: devices · Right-click: on/off"
                onClicked: b => {
                    if (b === Qt.RightButton) win.run([win.home + "/.config/waybar/scripts/bt-toggle.sh"])
                    else win.run(["blueman-manager"])
                }
            }
        }

        Pill {
            id: battery
            readonly property var dev: UPower.displayDevice
            readonly property int pct: Math.round((dev?.percentage ?? 0) * 100)
            readonly property bool charging: dev?.state === UPowerDeviceState.Charging
            readonly property bool full: dev?.state === UPowerDeviceState.FullyCharged
            readonly property bool critical: !charging && pct <= 15
            visible: dev?.ready ?? false
            hpad: 14
            tip: (charging ? win.dur(dev?.timeToFull ?? 0) + " until full" : full ? "Fully charged" : win.dur(dev?.timeToEmpty ?? 0) + " remaining")
                + "\nPower draw: " + Math.abs(dev?.changeRate ?? 0).toFixed(1) + " W"
            readonly property color fg: critical ? Theme.mist : (!charging && pct <= 30) ? Theme.sun : Theme.leaf
            Rectangle {   // critical: the whole pill turns pink
                parent: battery
                anchors.fill: parent
                z: -1
                radius: Theme.radius
                color: Theme.sakuraDk
                visible: battery.critical
            }
            Text {
                text: battery.full ? win.g(0xF06A5)
                    : (battery.charging ? win.pick(["󰢜", "󰂆", "󰂇", "󰂈", "󰢝", "󰂉", "󰢞", "󰂊", "󰂋", "󰂅"], battery.pct)
                                        : win.pick(["󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"], battery.pct))
                color: battery.fg
                font.family: Theme.iconFont
                font.pixelSize: 20
            }
            Text {
                text: battery.pct + "%"
                color: battery.fg
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
        }

        Pill {
            id: power
            hpad: 14
            tip: "Power menu"
            onClicked: win.run([win.home + "/.config/waybar/scripts/power-menu.sh"])
            Text {
                text: win.g(0xF0425)
                color: power.hovering ? Theme.mist : Theme.sakuraDk
                font.family: Theme.iconFont
                font.pixelSize: 20
            }
        }
    }

    // ================= hover panels =================
    HoverPanel {
        target: speaker
        SliderRow {
            Layout.fillWidth: true
            icon: Sys.muted ? win.g(0xF0E08) : win.pick(["󰕿", "󰖀", "󰕾"], Sys.volume)
            color: Theme.branch
            value: Sys.volume
            muted: Sys.muted
            onMoved: v => Sys.setVolume(v)
            onToggled: Sys.toggleMute()
        }
        Pill {
            Layout.alignment: Qt.AlignRight
            implicitHeight: 26
            hpad: 12
            onClicked: win.run(["pavucontrol"])
            Text {
                text: "Mixer"
                color: Theme.slate
                font.family: Theme.textFont
                font.pixelSize: 12
                font.weight: Font.DemiBold
            }
        }
    }
    HoverPanel {
        target: mic
        SliderRow {
            Layout.fillWidth: true
            icon: win.g(Sys.micMuted ? 0xF036D : 0xF036C)
            color: Theme.sakuraDk
            value: Sys.micVolume
            muted: Sys.micMuted
            onMoved: v => Sys.setMicVolume(v)
            onToggled: Sys.toggleMicMute()
        }
    }
    HoverPanel {
        target: light
        SliderRow {
            Layout.fillWidth: true
            icon: win.pick(["󰃚", "󰃛", "󰃜", "󰃝", "󰃞", "󰃟", "󰃠"], Sys.brightness)
            color: Theme.amber
            from: 5
            value: Sys.brightness
            mutable: false
            onMoved: v => Sys.setBrightness(v)
        }
    }
}
