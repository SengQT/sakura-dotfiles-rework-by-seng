import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Wayland
import Quickshell.Services.Mpris

PanelWindow {
    id: win
    required property var modelData
    screen: modelData

    function run(cmd) { Quickshell.execDetached(["env", "-u", "MALLOC_CONF", "-u", "QT_QUICK_BACKEND"].concat(cmd)) }
    function osd(kind, dir) { run(["swayosd-client", "--" + kind + "-volume", dir > 0 ? "raise" : "lower"]) }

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
            tip: "Apps\nClick: open (Super+R)"
            onClicked: win.run(["bash", "-c", "pkill wofi || ~/.config/wofi/drun.sh"])
            Text {
                text: "✿"
                color: launcher.hovering ? Theme.slate : Theme.sakuraDk
                font.pixelSize: 20
                font.family: Theme.textFont
            }
        }

        Workspaces {}

        Pill {
            id: appName
            readonly property string app: Sys.appName(ToplevelManager.activeToplevel?.appId ?? "")
            plain: app === ""
            tip: (app || "Desktop") + "\nClick: open terminal (Super+Q)"
            onClicked: win.run(["kitty"])
            Text {
                text: appName.app === "" ? "Desktop" : (appName.app.length > 30 ? appName.app.slice(0, 29) + "…" : appName.app)
                textFormat: Text.PlainText
                color: Theme.slate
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
            readonly property color tint: player?.isPlaying ? Theme.sakuraDk : Theme.steel
            visible: player !== null && title !== ""
            hpad: 14
            tip: title + "\n" + (player?.trackArtist ?? "") + "\n\nClick: play/pause · Right-click: next · Middle-click: previous\nScroll: volume"
            onClicked: b => {
                if (b === Qt.RightButton) player.next()
                else if (b === Qt.MiddleButton) player.previous()
                else player.togglePlaying()
            }
            onWheel: d => win.osd("output", d)
            Text {
                text: music.player?.isPlaying ? "󰎈" : "󰏤"
                color: music.tint
                font.family: Theme.iconFont
                font.pixelSize: 17
            }
            Text {
                text: music.title.length > 42 ? music.title.slice(0, 41) + "…" : music.title
                textFormat: Text.PlainText
                color: music.tint
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
        }

        Pill {
            id: bell
            readonly property bool dnd: Sys.bell.indexOf("dnd") === 0
            readonly property bool unread: Sys.bell.indexOf("notification") >= 0
            hpad: 14
            tip: "Notifications\nClick: open · Right-click: Do Not Disturb"
            onClicked: b => win.run(["swaync-client", b === Qt.RightButton ? "-d" : "-t", "-sw"])
            Text {
                text: bell.dnd ? "󰂛" : bell.unread ? "󱅫" : "󰂚"
                color: bell.dnd ? Theme.haze : bell.unread ? Theme.sakuraDk : Theme.steel
                font.family: Theme.iconFont
                font.pixelSize: 20
            }
        }
    }

    // ================= right =================
    RowLayout {
        anchors { right: parent.right; top: parent.top; topMargin: 2 }
        spacing: 6

        Tray {}

        Pill {
            tip: Sys.langTip
            onClicked: b => { if (b === Qt.RightButton) win.run(["fcitx5-configtool"]); else Sys.toggleLang() }
            Text {
                text: Sys.langText
                color: Sys.langClass === "zh" ? Theme.branch : Theme.accentText
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
                Layout.minimumWidth: 18
                horizontalAlignment: Text.AlignHCenter
            }
        }

        Pill {
            hpad: 6
            spacing: 2
            hoverable: false

            Control {
                icon: Sys.volumeIcon
                label: Sys.muted ? "" : Sys.volume + "%"
                color: Theme.branch
                value: Sys.volume
                muted: Sys.muted
                onMoved: v => Sys.setVolume(v)
                onToggled: Sys.toggleMute()
                onClicked: b => { if (b === Qt.RightButton) Sys.toggleMute(); else win.run(["pavucontrol"]) }
                onWheel: d => win.osd("output", d)
                panelExtra: Pill {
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
            Control {
                icon: Sys.micIcon
                color: Theme.sakuraDk
                value: Sys.micVolume
                muted: Sys.micMuted
                onMoved: v => Sys.setMicVolume(v)
                onToggled: Sys.toggleMicMute()
                onClicked: Sys.toggleMicMute()
                onWheel: d => win.osd("input", d)
            }
            Control {
                icon: Sys.brightnessIcon
                label: Sys.brightness + "%"
                color: Theme.amber
                from: 5
                value: Sys.brightness
                mutable: false
                onMoved: v => Sys.setBrightness(v)
                onWheel: d => Sys.setBrightness(Sys.brightness + (d > 0 ? 5 : -5))
            }
            Control {
                slider: false
                icon: Sys.netKind === "wifi" ? Theme.pick(["󰤯", "󰤟", "󰤢", "󰤥", "󰤨"], Sys.netSignal)
                    : Theme.glyph(Sys.netKind === "eth" ? 0xF0200 : 0xF092E)
                color: Sys.netKind === "off" ? Theme.off : Theme.bird
                tip: Sys.netKind === "wifi" ? "Wi-Fi: " + Sys.netName + " (" + Sys.netSignal + "%)\nClick: networks · Right-click: iwctl"
                    : Sys.netKind === "eth" ? "Wired: " + Sys.netName : "Not connected\nClick: networks"
                onClicked: b => {
                    if (b === Qt.RightButton) win.run(["kitty", "--title", "wifi", "-e", "iwctl"])
                    else win.run([Sys.home + "/.local/bin/sakura-run", "wifi"])
                }
            }
            Control {
                visible: Sys.gpuState !== "missing"
                slider: false
                icon: Theme.glyph(Sys.gpuOn ? 0xF04C5 : 0xF0F86)
                label: Sys.gpuBusy ? "…" : Sys.gpuOn ? "ON" : Sys.gpuState === "off" ? "OFF" : "!"
                labelWidth: 28
                labelColor: Sys.gpuOn && !Sys.gpuBusy ? Theme.sun : Theme.steel
                color: Sys.gpuOn && !Sys.gpuBusy ? Theme.sun : Theme.off
                tip: Sys.gpuBusy ? "GPU boost: switching…"
                    : Sys.gpuOn ? "GPU boost is on: faster, hotter\nSuper+G or click: turn off"
                    : Sys.gpuState === "off" ? "GPU boost is off\nSuper+G or click: turn on"
                    : "GPU boost didn't switch properly\nSuper+G or click: back to the cooler limit"
                onClicked: Sys.toggleGpuBoost()
            }
            Control {
                visible: Sys.tsState !== "missing"
                slider: false
                icon: Theme.glyph(Sys.tsOn ? 0xF0318 : 0xF0319)
                color: Sys.tsOn && !Sys.tsBusy ? Theme.bird : Theme.off
                tip: Sys.tsBusy ? "Tailscale: switching…"
                    : Sys.tsState === "Running" ? "Tailscale is on\nClick: turn off"
                    : Sys.tsState === "Starting" ? "Tailscale: connecting…\nClick: turn off"
                    : Sys.tsState === "Stopped" ? "Tailscale is off\nClick: turn on"
                    : Sys.tsState === "NeedsLogin" ? "Tailscale needs a login\nClick: get the link"
                    : "Tailscale isn't responding\nClick: try to turn on"
                onClicked: Sys.toggleTailscale()
            }
            Control {
                id: bluetooth
                readonly property bool on: Sys.btAdapter?.enabled ?? false
                readonly property int n: Sys.btConnected.length
                slider: false
                icon: Theme.glyph(!on ? 0xF00B2 : n > 0 ? 0xF00B1 : 0xF00AF)
                label: n > 0 ? "" + n : ""
                color: !on ? Theme.off : n > 0 ? Theme.bird : Theme.branch
                tip: !on ? "Bluetooth is off\nRight-click: turn on"
                    : (n > 0 ? "Connected:\n" + Sys.btConnected.map(d => "  " + d.name).join("\n") + "\n" : "Bluetooth: on\n") + "Click: devices · Right-click: on/off"
                onClicked: b => win.run(b === Qt.RightButton ? [Sys.scripts + "bt-toggle.sh"] : ["blueman-manager"])
            }
        }

        Battery {}

        Pill {
            id: power
            hpad: 14
            tip: "Power menu"
            onClicked: win.run([Sys.scripts + "power-menu.sh"])
            Text {
                text: Theme.glyph(0xF0425)
                color: power.hovering ? Theme.slate : Theme.sakuraDk
                font.family: Theme.iconFont
                font.pixelSize: 20
            }
        }
    }
}
