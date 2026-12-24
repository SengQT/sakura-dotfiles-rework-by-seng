import QtQuick
import Quickshell

// Hover tooltip under `target` (anything with a `hovering` property), like waybar's.
PopupWindow {
    id: root
    required property Item target
    property string text: ""
    property bool enabled: true
    readonly property bool want: enabled && text !== "" && target.hovering

    anchor.item: target
    anchor.edges: Edges.Bottom
    anchor.gravity: Edges.Bottom
    anchor.rect.height: target.height + 10
    anchor.adjustment: PopupAdjustment.Slide
    color: "transparent"
    visible: false
    implicitWidth: label.width + 24
    implicitHeight: label.implicitHeight + 16

    onWantChanged: { if (want) delay.restart(); else { delay.stop(); visible = false } }
    Timer { id: delay; interval: 500; onTriggered: root.visible = root.want }

    Rectangle {
        anchors.fill: parent
        radius: 12
        color: Qt.alpha(Theme.mist, 0.97)
        border.width: 2
        border.color: Theme.sakura
        Text {
            id: label
            anchors.centerIn: parent
            text: root.text
            textFormat: Text.PlainText
            width: Math.min(implicitWidth, 420)
            elide: Text.ElideRight
            color: Theme.slate
            font.family: Theme.textFont
            font.pixelSize: 13
            font.weight: Font.DemiBold
        }
    }
}
