pragma Singleton
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Services.Pipewire
import Quickshell.Services.UPower
import Quickshell.Bluetooth

// Everything the bar shows that comes from the system.
Singleton {
    id: root

    // ---- audio (PipeWire) ----
    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var source: Pipewire.defaultAudioSource
    PwObjectTracker { objects: [root.sink, root.source].filter(o => o) }

    readonly property int volume: sink?.audio ? Math.round(sink.audio.volume * 100) : 0
    readonly property bool muted: sink?.audio ? sink.audio.muted : false
    readonly property int micVolume: source?.audio ? Math.round(source.audio.volume * 100) : 0
    readonly property bool micMuted: source?.audio ? source.audio.muted : true

    function setVolume(p) { if (sink?.audio) sink.audio.volume = Math.max(0, Math.min(100, p)) / 100 }
    function setMicVolume(p) { if (source?.audio) source.audio.volume = Math.max(0, Math.min(100, p)) / 100 }
    function toggleMute() { if (sink?.audio) sink.audio.muted = !sink.audio.muted }
    function toggleMicMute() { if (source?.audio) source.audio.muted = !source.audio.muted }

    // ---- brightness ----
    property int brightness: 100
    function setBrightness(p) {
        brightness = Math.max(5, Math.min(100, p))
        Quickshell.execDetached(["brightnessctl", "-q", "set", brightness + "%"])
    }
    Process {
        id: blProc
        command: ["brightnessctl", "-m"]
        stdout: StdioCollector {
            onStreamFinished: {
                const v = parseInt(text.trim().split(",")[3])
                if (!isNaN(v)) root.brightness = v
            }
        }
    }
    Timer { interval: 2000; running: true; repeat: true; triggeredOnStart: true; onTriggered: blProc.running = true }

    // ---- OSD helpers (scroll on an icon) ----
    function osd(arg) { Quickshell.execDetached(["swayosd-client"].concat(arg)) }

    // ---- keyboard language (fcitx5, via the existing lang.sh) ----
    property string langText: "EN"
    property string langClass: "en"
    property string langTip: ""
    readonly property string langScript: Quickshell.env("HOME") + "/.config/waybar/scripts/lang.sh"
    function toggleLang() { Quickshell.execDetached([langScript, "toggle"]); langTimer.restart() }
    Process {
        id: langProc
        command: [root.langScript]
        stdout: StdioCollector {
            onStreamFinished: {
                try {
                    const j = JSON.parse(text)
                    root.langText = j.text; root.langClass = j.class; root.langTip = j.tooltip ?? ""
                } catch (e) {}
            }
        }
    }
    Timer { id: langTimer; interval: 1000; running: true; repeat: true; triggeredOnStart: true; onTriggered: langProc.running = true }

    // ---- network (iwd) ----
    property string netKind: "off"
    property string netName: ""
    property int netSignal: 0
    Process {
        id: netProc
        command: [Quickshell.shellDir + "/scripts/net.sh"]
        stdout: StdioCollector {
            onStreamFinished: {
                const p = text.trim().split("|")
                root.netKind = p[0] || "off"; root.netName = p[1] ?? ""; root.netSignal = parseInt(p[2]) || 0
            }
        }
    }
    Timer { interval: 4000; running: true; repeat: true; triggeredOnStart: true; onTriggered: netProc.running = true }

    // ---- Bluetooth ----
    readonly property var btAdapter: Bluetooth.defaultAdapter
    property int btTick: 0
    Timer { interval: 3000; running: true; repeat: true; onTriggered: root.btTick++ }   // device.connected has no list signal
    readonly property var btConnected: {
        btTick
        return btAdapter ? btAdapter.devices.values.filter(d => d.connected) : []
    }

    // ---- battery ----
    readonly property var bat: UPower.displayDevice

    // ---- notification bell (swaync) ----
    property string bell: "none"
    Process {
        id: bellProc
        running: true
        command: ["swaync-client", "-swb"]
        stdout: SplitParser {
            onRead: line => { try { root.bell = JSON.parse(line).alt ?? "none" } catch (e) {} }
        }
        onExited: bellRetry.start()
    }
    Timer { id: bellRetry; interval: 5000; onTriggered: bellProc.running = true }
}
