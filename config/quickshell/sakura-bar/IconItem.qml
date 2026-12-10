import QtQuick
import QtQuick.Layouts

// One icon (+ optional small label) inside the controls pill, with its own hover highlight.
Item {
    id: root
    property string icon: ""
    property string label: ""
    property color color: Theme.slate
    property string tip: ""
    property bool tipEnabled: true      // off when a hover panel opens instead
    readonly property bool hovering: hh.hovered
    signal clicked(int button)
    signal wheel(int dir)

    implicitWidth: row.implicitWidth + 20
    implicitHeight: 26

    Rectangle {
        anchors.fill: parent
        radius: Math.min(10, Theme.radius)
        color: root.hovering ? Qt.alpha(Theme.sakura, 0.25) : "transparent"
    }
    HoverHandler { id: hh }
    MouseArea {
        anchors.fill: parent
        acceptedButtons: Qt.LeftButton | Qt.RightButton | Qt.MiddleButton
        onClicked: m => root.clicked(m.button)
        onWheel: w => root.wheel(w.angleDelta.y > 0 ? 1 : -1)
    }
    RowLayout {
        id: row
        anchors.centerIn: parent
        spacing: 8
        Text {
            text: root.icon
            color: root.color
            font.family: Theme.iconFont
            font.pixelSize: 20
        }
        Text {
            visible: root.label !== ""
            text: root.label
            color: root.color
            font.family: Theme.textFont
            font.pixelSize: 13
            font.weight: Font.DemiBold
        }
    }
    Tip { target: root; text: root.tip; enabled: root.tipEnabled }
}
