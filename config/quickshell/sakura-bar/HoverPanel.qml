import QtQuick
import QtQuick.Layouts
import Quickshell

// The little panel that drops below an icon while the pointer is on the icon or on the panel.
PopupWindow {
    id: root
    required property Item target
    default property alias content: col.data
    property bool enabled: true
    property bool want: enabled && (target.hovering || ph.hovered)

    anchor.item: target
    anchor.edges: Edges.Bottom
    anchor.gravity: Edges.Bottom
    anchor.rect.height: target.height + 8
    anchor.adjustment: PopupAdjustment.Slide
    color: "transparent"
    visible: false
    implicitWidth: 250
    implicitHeight: col.implicitHeight + 28

    onWantChanged: {
        if (want) { PanelState.active = root; closeDelay.stop(); visible = true }
        else closeDelay.restart()
    }
    // moving to another icon: this panel goes at once instead of lingering for the close delay
    Connections {
        target: PanelState
        function onActiveChanged() {
            if (PanelState.active !== root && !root.want) { closeDelay.stop(); root.visible = false }
        }
    }
    Timer { id: closeDelay; interval: 200; onTriggered: root.visible = root.want }

    HoverHandler { id: ph }
    Rectangle {
        anchors { fill: parent; topMargin: 2 }
        radius: Math.min(16, Theme.radius + 2)
        color: Qt.alpha(Theme.mist, 0.94)
        border.width: 1
        border.color: Qt.alpha(Theme.slate, 0.18)
        ColumnLayout {
            id: col
            anchors { fill: parent; margins: 14 }
            spacing: 8
        }
    }
}
