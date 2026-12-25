import QtQuick
import Quickshell
import Quickshell.Io

// Run `command` every `interval` ms and pass its stdout to `output`.
Scope {
    id: root
    property var command: []
    property int interval: 2000
    signal output(string text)
    property bool pending: false
    function refresh() { if (proc.running) pending = true; else proc.running = true }

    Process {
        id: proc
        command: root.command
        stdout: StdioCollector { onStreamFinished: root.output(text) }
        onExited: if (root.pending) { root.pending = false; proc.running = true }
    }
    Timer { interval: root.interval; running: true; repeat: true; triggeredOnStart: true; onTriggered: proc.running = true }
}
