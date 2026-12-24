import QtQuick
import Quickshell
import Quickshell.Hyprland
import Quickshell.Wayland
import Quickshell.Widgets

PanelWindow {
    id: root
    property var choices: []
    property int current: 0
    readonly property int columns: choices.length === 4 ? 2 : Math.max(1, Math.min(choices.length, 3))
    readonly property int rows: Math.max(1, Math.ceil(choices.length / columns))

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
        Sys.pickWindow(address)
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
        readonly property int twoRowWidth: (Math.floor((root.height - 120) / Math.min(root.rows, 2)) - 100) * 2 + 44
        height: Math.min(root.rows * cellHeight, root.height - 120)
        cellWidth: Math.min(760, Math.floor((root.width - 80) / root.columns), twoRowWidth)
        cellHeight: Math.floor((cellWidth - 44) / 2) + 100
        interactive: root.rows * cellHeight > height
        clip: interactive
        model: root.choices
        currentIndex: root.current

        delegate: Item {
            id: card
            required property var modelData
            required property int index
            readonly property bool selected: index === root.current
            readonly property var toplevel: Hyprland.toplevels.values.find(t => "0x" + t.address === modelData) ?? null
            readonly property string appId: toplevel?.wayland?.appId ?? ""
            width: grid.cellWidth
            height: grid.cellHeight
            Accessible.role: Accessible.Button
            Accessible.name: title.text + ", " + app.text

            Rectangle {
                anchors { fill: parent; margins: 10 }
                radius: Math.min(16, Theme.radius + 2)
                color: Theme.mist
                border.width: card.selected ? 5 : 1
                border.color: card.selected ? Theme.accentText : Qt.alpha(Theme.slate, 0.18)

                Item {
                    id: preview
                    anchors { top: parent.top; left: parent.left; right: parent.right; margins: 12 }
                    height: grid.cellHeight - 100
                    ScreencopyView {
                        id: picture
                        anchors.centerIn: parent
                        captureSource: card.toplevel?.wayland ?? null
                        constraintSize: Qt.size(preview.width, preview.height)
                        live: card.selected
                    }
                    IconImage {
                        anchors.centerIn: parent
                        implicitSize: 64
                        visible: !picture.hasContent
                        source: Sys.appIcon(card.appId)
                    }
                }
                Column {
                    anchors { top: preview.bottom; left: parent.left; right: parent.right; margins: 12 }
                    spacing: 2
                    Text {
                        id: title
                        width: parent.width
                        text: card.toplevel?.title ?? ""
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        color: Theme.slate
                        font { family: Theme.textFont; pixelSize: 17; weight: card.selected ? Font.Bold : Font.Normal }
                    }
                    Text {
                        id: app
                        width: parent.width
                        text: Sys.appName(card.appId) + (Sys.isHidden(card.toplevel) ? ", hidden" : "")
                        textFormat: Text.PlainText
                        elide: Text.ElideRight
                        color: Theme.slate
                        font { family: Theme.textFont; pixelSize: 14 }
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
