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
    property bool plain: false          // background only while hovered, no border or shadow (icons inside a pill)
    property color fill: Qt.alpha(Theme.mist, Theme.bgAlpha)
    readonly property bool lit: hoverable && hovering
    readonly property bool hovering: hh.hovered
    signal clicked(int button)
    signal wheel(int dir)               // +1 up, -1 down

    implicitHeight: 30
    implicitWidth: row.implicitWidth + hpad * 2

    Rectangle {
        anchors.fill: parent
        radius: root.plain ? Math.min(10, Theme.radius) : Theme.radius
        color: root.lit ? (root.plain ? Qt.alpha(Theme.sakura, 0.25) : Qt.tint(root.fill, Qt.alpha(Theme.sakura, 0.25))) : root.plain ? "transparent" : root.fill
        border.width: !root.plain && Theme.borderRole !== "" ? Theme.borderWidth : 0
        border.color: Qt.alpha(Theme.c(Theme.borderRole), Theme.borderAlpha)
        layer.enabled: GraphicsInfo.api !== GraphicsInfo.Software && !root.plain && (Theme.glowAlpha > 0 || Theme.shadowAlpha > 0)
        layer.effect: MultiEffect {
            shadowEnabled: true
            shadowBlur: 0.6
            shadowColor: Theme.glowAlpha > 0 ? Qt.alpha(Theme.c(Theme.glowRole), Theme.glowAlpha) : Qt.alpha(Theme.slate, Theme.shadowAlpha)
            shadowVerticalOffset: Theme.glowAlpha > 0 ? 0 : 2
        }
        Rectangle {
            visible: !root.plain && Theme.underlineRole !== ""
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
            height: 3
            radius: 1
            color: Theme.c(Theme.underlineRole)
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
