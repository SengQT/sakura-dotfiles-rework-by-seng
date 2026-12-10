import QtQuick
import Quickshell
import Quickshell.Widgets
import Quickshell.Services.SystemTray

Pill {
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
                    else it.activate()
                }
            }
        }
    }
}
