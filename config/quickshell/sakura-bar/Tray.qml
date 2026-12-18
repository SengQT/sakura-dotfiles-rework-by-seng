import QtQuick
import Quickshell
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

    visible: SystemTray.items.values.length > 0
    hpad: 10
    spacing: 8
    hoverable: false

    Repeater {
        model: SystemTray.items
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
                        if (win && !win.activated) win.activate()
                        else it.activate()  // hidden -> app shows it; already focused -> app hides it
                    }
                }
            }
        }
    }
}
