import QtQuick

// Drag, click or scroll. `value` is shown; `moved(v)` is what the user asked for.
Item {
    id: root
    property real from: 0
    property real to: 100
    property real value: 0
    property color accent: Theme.sakuraDk
    signal moved(real v)

    implicitHeight: 20
    implicitWidth: 160

    function at(x) { return Math.round(from + Math.max(0, Math.min(1, x / width)) * (to - from)) }

    Rectangle {
        id: trough
        anchors { left: parent.left; right: parent.right; verticalCenter: parent.verticalCenter }
        height: 6
        radius: 3
        color: Qt.alpha(Theme.haze, 0.8)
        Rectangle {
            width: parent.width * Math.max(0, Math.min(1, (root.value - root.from) / (root.to - root.from)))
            height: parent.height
            radius: 3
            color: root.accent
        }
    }
    Rectangle {
        id: knob
        width: 14; height: 14; radius: 7
        anchors.verticalCenter: parent.verticalCenter
        x: (root.width - width) * Math.max(0, Math.min(1, (root.value - root.from) / (root.to - root.from)))
        color: "white"
        border.width: 1
        border.color: Qt.alpha(Theme.slate, 0.25)
    }
    MouseArea {
        anchors.fill: parent
        onPressed: m => root.moved(root.at(m.x))
        onPositionChanged: m => { if (pressed) root.moved(root.at(m.x)) }
        onWheel: w => root.moved(Math.max(root.from, Math.min(root.to, root.value + (w.angleDelta.y > 0 ? 5 : -5))))
    }
}
