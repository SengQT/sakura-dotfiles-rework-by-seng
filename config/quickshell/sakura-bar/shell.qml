import Quickshell
import Quickshell.Io

// Pixel Sakura top bar. Start with: qs -c sakura-bar
ShellRoot {
    Variants {
        model: Quickshell.screens
        Bar {}
    }
    IpcHandler {
        target: "theme"
        function reload(): void { Theme.reload() }
    }
    IpcHandler {
        target: "gpu"
        function toggle(): void { Sys.toggleGpuBoost() }
    }
    WindowPicker {}
}
