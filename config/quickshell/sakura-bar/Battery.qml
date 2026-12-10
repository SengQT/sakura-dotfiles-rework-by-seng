import QtQuick
import Quickshell.Services.UPower

Pill {
    id: root
    readonly property var dev: UPower.displayDevice
    readonly property int pct: Math.round((dev?.percentage ?? 0) * 100)
    readonly property bool charging: dev?.state === UPowerDeviceState.Charging
    readonly property bool full: dev?.state === UPowerDeviceState.FullyCharged
    readonly property bool critical: !charging && pct <= 15
    readonly property color fg: critical ? Theme.mist : (!charging && pct <= 30) ? Theme.sun : Theme.leaf

    function dur(s) {
        const h = Math.floor(s / 3600), m = Math.round(s % 3600 / 60)
        return (h ? h + (h === 1 ? " hour " : " hours ") : "") + (m ? m + (m === 1 ? " min" : " mins") : "")
    }

    visible: dev?.ready ?? false
    hpad: 14
    fill: critical ? Theme.sakuraDk : Qt.alpha(Theme.mist, Theme.bgAlpha)
    tip: (charging ? dur(dev?.timeToFull ?? 0) + " until full" : full ? "Fully charged" : dur(dev?.timeToEmpty ?? 0) + " remaining")
        + "\nPower draw: " + Math.abs(dev?.changeRate ?? 0).toFixed(1) + " W"

    Text {
        text: root.full ? Theme.glyph(0xF06A5)
            : Theme.pick(root.charging ? ["󰢜", "󰂆", "󰂇", "󰂈", "󰢝", "󰂉", "󰢞", "󰂊", "󰂋", "󰂅"]
                                       : ["󰁺", "󰁻", "󰁼", "󰁽", "󰁾", "󰁿", "󰂀", "󰂁", "󰂂", "󰁹"], root.pct)
        color: root.fg
        font.family: Theme.iconFont
        font.pixelSize: 20
    }
    Text {
        text: root.pct + "%"
        color: root.fg
        font.family: Theme.textFont
        font.pixelSize: 13
        font.weight: Font.DemiBold
    }
}
