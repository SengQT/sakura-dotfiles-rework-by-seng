import QtQuick
import Quickshell
import Quickshell.Io

// Run `command` every `interval` ms and pass its stdout to `output`.
Scope {
    id: root
    property var command: []
    property int interval: 2000
    signal output(string text)
    function refresh() { proc.running = true }

    Process {
        id: proc
        command: root.command
        stdout: StdioCollector { onStreamFinished: root.output(text) }
    }
    Timer { interval: root.interval; running: true; repeat: true; triggeredOnStart: true; onTriggered: root.refresh() }
}
