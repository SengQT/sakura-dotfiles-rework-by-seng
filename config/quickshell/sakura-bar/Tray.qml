import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Widgets
import Quickshell.Services.SystemTray
import Quickshell.Wayland

Pill {
    // tray id "TelegramDesktop" vs window appId "org.telegram.desktop": compare letters only
    function norm(s) { return (s || "").toLowerCase().replace(/[^a-z0-9]/g, "") }
    function windowFor(id) {
        const key = norm(id)
        return key ? ToplevelManager.toplevels.values.find(t => norm(t.appId).includes(key)) : null
    }

    function bringBack(toplevel) {
        Quickshell.execDetached(["hyprctl", "eval", `sakuraPickWindow("0x${toplevel.address}")`])
    }
    readonly property var keyboard: SystemTray.items.values.filter(i => norm(i.id).includes("fcitx"))
    readonly property var apps: SystemTray.items.values.filter(i => !keyboard.includes(i))
    readonly property var hidden: Hyprland.toplevels.values.filter(t => t.workspace?.name === "special:hidden")
    readonly property var trayWindows: SystemTray.items.values.map(i => windowFor(i.id)).filter(w => w)

    visible: SystemTray.items.values.length + hidden.length > 0
    hpad: 10
    spacing: 8
    hoverable: false

    Repeater {
        model: hidden.filter(t => !trayWindows.includes(t.wayland))
        delegate: Item {
            id: app
            required property var modelData
            readonly property string appId: modelData.wayland?.appId ?? ""
            readonly property bool hovering: hover.hovered
            implicitWidth: 16
            implicitHeight: 16
            IconImage {
                anchors.fill: parent
                source: Quickshell.iconPath(DesktopEntries.heuristicLookup(app.appId)?.icon ?? app.appId, "application-x-executable")
            }
            HoverHandler { id: hover }
            MouseArea { anchors.fill: parent; onClicked: bringBack(app.modelData) }
            Tip { target: app; text: "Hidden: " + app.modelData.title }
        }
    }
    Repeater {
        model: apps.concat(keyboard)
        delegate: Item {
            id: item
            required property var modelData
            implicitWidth: 16
            implicitHeight: 16
            IconImage { anchors.fill: parent; source: item.modelData.icon }
            QsMenuAnchor {
                id: menu
                menu: item.modelData.menu
                anchor.item: item
                anchor.edges: Edges.Bottom
                anchor.gravity: Edges.Bottom
                anchor.rect.height: item.height + 12
            }
            MouseArea {
                anchors.fill: parent
                acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
                onClicked: b => {
                    const it = item.modelData
                    if (b === Qt.MiddleButton) it.secondaryActivate()
                    else if (b === Qt.RightButton || it.onlyMenu) { if (it.hasMenu) menu.open() }
                    else {
                        // apps can't raise themselves on Wayland, so jump to the open window ourselves
                        const win = windowFor(it.id)
                        const hiddenWin = hidden.find(t => t.wayland === win)
                        if (win && hiddenWin) bringBack(hiddenWin)
                        else if (win && !win.activated) win.activate()
                        else it.activate()  // hidden -> app shows it; already focused -> app hides it
                    }
                }
            }
        }
    }
}
