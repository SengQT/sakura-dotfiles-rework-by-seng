import QtQuick
import QtQuick.Layouts

// One icon in the controls pill. With `slider` (volume, mic, brightness) hovering it drops a slider
// panel below; without, it just shows a tooltip (Wi-Fi, Bluetooth).
Pill {
    id: root
    property string icon: ""
    property string label: ""
    property color labelColor: color
    property int labelWidth: 0
    property color color: Theme.slate
    property bool slider: true
    property int value: 0
    property int from: 0
    property bool muted: false
    property bool mutable: true
    property alias panelExtra: panel.content      // extra rows under the slider
    signal moved(real v)
    signal toggled()

    plain: true
    hpad: 10
    implicitHeight: 26

    Text {
        text: root.icon
        color: root.muted ? Theme.off : root.color
        font.family: Theme.iconFont
        font.pixelSize: 20
    }
    Text {
        visible: root.label !== ""
        text: root.label
        color: root.muted ? Theme.off : root.labelColor
        horizontalAlignment: Text.AlignHCenter
        Layout.minimumWidth: root.labelWidth
        font.family: Theme.textFont
        font.pixelSize: 13
        font.weight: Font.DemiBold
    }
    HoverPanel {
        id: panel
        target: root
        enabled: root.slider
        SliderRow {
            Layout.fillWidth: true
            icon: root.icon
            color: root.color
            from: root.from
            value: root.value
            muted: root.muted
            mutable: root.mutable
            onMoved: v => root.moved(v)
            onToggled: root.toggled()
        }
    }
}
