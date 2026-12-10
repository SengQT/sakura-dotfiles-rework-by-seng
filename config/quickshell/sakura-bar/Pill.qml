import QtQuick
import QtQuick.Effects
import QtQuick.Layouts

// The rounded mist capsule every bar section sits in; its shape follows the theme's bar.json.
Item {
    id: root
    default property alias content: row.data
    property real hpad: Theme.hpad
    property real spacing: 6
    property string tip: ""
    property bool hoverable: true
    property bool plain: false          // no background at all (e.g. an empty window title)
    readonly property bool hovering: hh.hovered
    signal clicked(int button)
    signal wheel(int dir)               // +1 up, -1 down

    implicitHeight: 30
    implicitWidth: row.implicitWidth + hpad * 2

    Rectangle {
        id: bg
        anchors.fill: parent
        visible: !root.plain
        radius: Theme.radius
        color: root.hoverable && root.hovering ? Qt.alpha(Theme.sakura, 0.25) : Qt.alpha(Theme.mist, Theme.bgAlpha)
        border.width: Theme.borderRole !== "" ? Theme.borderWidth : 0
        border.color: Theme.borderRole !== "" ? Qt.alpha(Theme[Theme.borderRole], Theme.borderAlpha) : "transparent"
        layer.enabled: !root.plain && (Theme.glowAlpha > 0 || Theme.shadowAlpha > 0)
        layer.effect: MultiEffect {
            shadowEnabled: true
            shadowBlur: 0.6
            shadowColor: Theme.glowAlpha > 0 ? Qt.alpha(Theme[Theme.glowRole], Theme.glowAlpha) : Qt.alpha(Theme.slate, Theme.shadowAlpha)
            shadowVerticalOffset: Theme.glowAlpha > 0 ? 0 : 2
        }
        Rectangle {
            visible: Theme.underlineRole !== ""
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 3
            radius: 1
            color: Theme.underlineRole !== "" ? Theme[Theme.underlineRole] : "transparent"
        }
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
        spacing: root.spacing
    }

    Tip { target: root; text: root.tip }
}
