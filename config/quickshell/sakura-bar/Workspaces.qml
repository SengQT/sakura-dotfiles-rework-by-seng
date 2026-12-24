import QtQuick
import QtQuick.Layouts
import Quickshell
import Quickshell.Hyprland

// Workspace buttons 1-9, shown while active or occupied. (Hyprland's Lua config needs hyprctl dispatch.)
Pill {
    id: root
    hpad: 4
    spacing: 0

    function goTo(arg) { Quickshell.execDetached(["hyprctl", "dispatch", "hl.dsp.focus({ workspace = " + arg + " })"]) }
    onWheel: d => goTo('"e' + (d > 0 ? "-1" : "+1") + '"')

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
            color: active ? Theme.sakura : hover.hovered ? Theme.cloud : "transparent"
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
                color: ws.active && Theme.mist.hslLightness < 0.5 ? Theme.mist : ws.active || hover.hovered ? Theme.slate : Theme.steel
                font.family: Theme.textFont
                font.pixelSize: 13
                font.weight: Font.DemiBold
            }
            HoverHandler { id: hover }
            MouseArea { anchors.fill: parent; onClicked: root.goTo(ws.n) }
        }
    }
}
