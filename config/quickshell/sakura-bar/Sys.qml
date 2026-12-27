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
    readonly property string home: Quickshell.env("HOME")
    readonly property string scripts: home + "/.config/waybar/scripts/"   // lang.sh, bt-toggle.sh, power-menu.sh

    readonly property string hiddenWorkspace: "special:hidden"
    function isHidden(toplevel) { return toplevel?.workspace?.name === hiddenWorkspace }
    function pickWindow(address) { Quickshell.execDetached(["hyprctl", "eval", `sakuraPickWindow("${address}")`]) }
    function appName(id) { return id === "" ? "" : DesktopEntries.heuristicLookup(id)?.name ?? id }
    function appIcon(id) { return Quickshell.iconPath(DesktopEntries.heuristicLookup(id)?.icon ?? id, "application-x-executable") }

    // ---- audio (PipeWire) ----
    readonly property var sink: Pipewire.defaultAudioSink
    readonly property var source: Pipewire.defaultAudioSource
    PwObjectTracker { objects: [root.sink, root.source].filter(o => o) }

    readonly property int volume: sink?.audio ? Math.round(sink.audio.volume * 100) : 0
    readonly property bool muted: sink?.audio ? sink.audio.muted : false
    readonly property int micVolume: source?.audio ? Math.round(source.audio.volume * 100) : 0
    readonly property bool micMuted: source?.audio ? source.audio.muted : true
    readonly property string volumeIcon: muted ? Theme.glyph(0xF0E08) : Theme.pick(["󰕿", "󰖀", "󰕾"], volume)
    readonly property string micIcon: Theme.glyph(micMuted ? 0xF036D : 0xF036C)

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
    Poll {
        command: ["brightnessctl", "-m"]
        onOutput: t => { const v = parseInt(t.trim().split(",")[3]); if (!isNaN(v)) root.brightness = v }
    }
    readonly property string brightnessIcon: Theme.pick(["󰃚", "󰃛", "󰃜", "󰃝", "󰃞", "󰃟", "󰃠"], brightness)

    // ---- OSD helpers (scroll on an icon) ----
    function osd(arg) { Quickshell.execDetached(["swayosd-client"].concat(arg)) }

    // ---- keyboard language (fcitx5, via the existing lang.sh) ----
    property string langText: "EN"
    property string langClass: "en"
    property string langTip: ""
    function toggleLang() { Quickshell.execDetached([scripts + "lang.sh", "toggle"]) }
    Poll {
        command: [root.scripts + "lang.sh"]
        interval: 1000
        onOutput: t => {
            try { const j = JSON.parse(t); root.langText = j.text; root.langClass = j.class; root.langTip = j.tooltip ?? "" } catch (e) {}
        }
    }

    // ---- network (iwd) ----
    property string netKind: "off"
    property string netName: ""
    property int netSignal: 0
    Poll {
        command: [Quickshell.shellDir + "/scripts/net.sh"]
        interval: 4000
        onOutput: t => {
            const p = t.trim().split("|")
            root.netKind = p[0] || "off"; root.netName = p[1] ?? ""; root.netSignal = parseInt(p[2]) || 0
        }
    }

    // ---- Tailscale ----
    property string tsState: "missing"
    readonly property bool tsOn: tsState === "Running" || tsState === "Starting"
    readonly property bool tsBusy: tsSwitch.running
    function toggleTailscale() {
        if (tsBusy) return
        tsSwitch.command = [Quickshell.shellDir + "/scripts/tailscale.sh", tsOn ? "down" : "up"]
        tsSwitch.running = true
    }
    Process { id: tsSwitch; onExited: tsPoll.refresh() }
    Poll {
        id: tsPoll
        command: [Quickshell.shellDir + "/scripts/tailscale.sh"]
        interval: 4000
        onOutput: t => root.tsState = t.trim()
    }

    property string gpuState: "missing"
    readonly property bool gpuOn: gpuState === "on"
    property bool gpuBusy: false
    function toggleGpuBoost() {
        if (gpuBusy || gpuState === "missing") return
        gpuBusy = true
        gpuSwitch.command = [Quickshell.shellDir + "/scripts/gpu-boost.sh", gpuState === "off" ? "on" : "off"]
        gpuSwitch.running = true
    }
    Process { id: gpuSwitch; onExited: gpuPoll.refresh() }
    Poll {
        id: gpuPoll
        command: [Quickshell.shellDir + "/scripts/gpu-boost.sh"]
        interval: 4000
        onOutput: t => {
            root.gpuState = t.trim()
            root.gpuBusy = gpuSwitch.running
        }
    }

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
