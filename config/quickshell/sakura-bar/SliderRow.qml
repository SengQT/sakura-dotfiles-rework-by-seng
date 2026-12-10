import QtQuick
import QtQuick.Layouts

// [icon (click = mute)] [slider] [42%]
RowLayout {
    id: root
    property string icon: ""
    property color color: Theme.slate
    property real from: 0
    property int value: 0
    property bool muted: false
    property bool mutable: true
    signal moved(real v)
    signal toggled()
    spacing: 10

    Item {
        implicitWidth: 30; implicitHeight: 30
        Text {
            anchors.centerIn: parent
            text: root.icon
            color: root.muted ? Theme.off : root.color
            font.family: Theme.iconFont
            font.pixelSize: 20
        }
        MouseArea { anchors.fill: parent; enabled: root.mutable; onClicked: root.toggled() }
    }
    Slider {
        Layout.fillWidth: true
        from: root.from
        value: root.value
        accent: root.muted ? Theme.off : root.color
        onMoved: v => root.moved(v)
    }
    Text {
        text: root.value + "%"
        color: Theme.steel
        font.family: Theme.textFont
        font.pixelSize: 12
        font.weight: Font.DemiBold
        Layout.preferredWidth: 34
        horizontalAlignment: Text.AlignRight
    }
}
