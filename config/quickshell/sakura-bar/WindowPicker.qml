import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland

PanelWindow {
    id: root
    property var choices: []
    property int current: 0
    readonly property int columns: Math.max(1, Math.min(choices.length, 3))

    function open(addresses, start) {
        Hyprland.refreshToplevels()
        const monitor = Hyprland.focusedMonitor
        screen = Quickshell.screens.find(s => s.name === monitor?.name) ?? Quickshell.screens[0]
        choices = addresses
        current = start
        visible = true
    }
    function close() {
        visible = false
        choices = []
    }
    function pick(address) {
        close()
        Quickshell.execDetached(["hyprctl", "eval", `sakuraPickWindow("${address}")`])
    }

    Connections {
        target: Hyprland
        function onRawEvent(event) {
            if (event.name === "configreloaded") root.close()
            const [name, command, ...rest] = event.name === "custom" ? event.data.split(" ") : []
            if (name !== "windows") return
            if (command === "open") root.open(rest.slice(1), Number(rest[0]))
            else if (command === "select") root.current = Number(rest[0])
            else if (command === "close") root.close()
        }
    }

    visible: false
    anchors { top: true; bottom: true; left: true; right: true }
    exclusionMode: ExclusionMode.Ignore
    color: Qt.alpha("#080a12", 0.55)
    WlrLayershell.namespace: "sakura-window-picker"
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

    MouseArea {
        anchors.fill: parent
        onClicked: root.pick("")
    }

    GridView {
        id: grid
        anchors.centerIn: parent
        width: root.columns * cellWidth
        height: Math.min(Math.ceil(root.choices.length / root.columns) * cellHeight, root.height - 120)
        cellWidth: Math.min(760, Math.floor((root.width - 80) / root.columns))
        cellHeight: Math.round((cellWidth - 44) * 9 / 16) + 100
        interactive: Math.ceil(root.choices.length / root.columns) * cellHeight > height
        clip: interactive
        model: root.choices
        currentIndex: root.current

        delegate: Item {
            id: card
            required property var modelData
            required property int index
            readonly property bool selected: index === root.current
            readonly property var toplevel: Hyprland.toplevels.values.find(t => "0x" + t.address === modelData) ?? null
            readonly property string app: toplevel?.wayland?.appId ?? ""
            width: grid.cellWidth
            height: grid.cellHeight
            Accessible.role: Accessible.Button
            Accessible.name: action.text + ", " + title.text

            Rectangle {
                anchors { fill: parent; margins: 10 }
                radius: Math.min(16, Theme.radius + 2)
                color: Theme.mist
                border.width: card.selected ? 3 : 1
                border.color: card.selected ? Theme.sakuraDk : Qt.alpha(Theme.slate, 0.18)

                Item {
                    id: preview
                    anchors { top: parent.top; left: parent.left; right: parent.right; margins: 12 }
                    height: grid.cellHeight - 100
                    ScreencopyView {
                        id: picture
                        anchors.centerIn: parent
                        captureSource: card.toplevel?.wayland ?? null
                        constraintSize: Qt.size(preview.width, preview.height)
                        live: true
                    }
                    Text {
                        anchors.centerIn: parent
                        visible: !picture.hasContent
                        text: card.app
                        color: Theme.steel
                        font { family: Theme.textFont; pixelSize: 18 }
                    }
                }
                Column {
                    anchors { top: preview.bottom; left: parent.left; right: parent.right; margins: 12 }
                    spacing: 2
                    Text {
                        id: action
                        text: card.toplevel?.workspace?.name === "special:hidden" ? card.app + "  ·  hidden" : card.app
                        color: Theme.sakuraDk
                        font { family: Theme.textFont; pixelSize: 15; bold: true }
                    }
                    Text {
                        id: title
                        width: parent.width
                        text: card.toplevel?.title ?? ""
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        color: Theme.slate
                        font { family: Theme.textFont; pixelSize: 17 }
                    }
                }
            }
            MouseArea {
                anchors { fill: parent; margins: 10 }
                onClicked: root.pick(card.modelData)
            }
        }
    }
}
