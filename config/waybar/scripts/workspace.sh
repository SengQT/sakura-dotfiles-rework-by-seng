#!/usr/bin/env bash
# One workspace button for waybar (custom/wsN). Usage: workspace.sh N
# Prints JSON whenever Hyprland reports a workspace/window change.
# Shown only while the workspace is active or has windows (empty text hides the button).
# (Waybar's built-in hyprland/workspaces can't switch workspaces on the new Lua config.)

n="$1"
sock="$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock"

print_state() {
    local active windows class
    active=$(hyprctl activeworkspace | awk 'NR == 1 { print $2 }')
    windows=$(hyprctl workspaces | awk -v n="$n" '
        /^workspace / { cur = $2 }
        /^\twindows:/ && cur == n { print $2 }')
    if [ "$active" = "$n" ]; then
        class="active"
    elif [ "${windows:-0}" -gt 0 ]; then
        class="occupied"
    else
        echo '{"text":""}'
        return
    fi
    local tip="Workspace $n"
    [ "${windows:-0}" -gt 0 ] && tip="$tip — ${windows} window(s)"
    printf '{"text":"%s","class":"%s","tooltip":"%s"}\n' "$n" "$class" "$tip"
}

print_state
ncat -U "$sock" 2>/dev/null | while read -r line; do
    case "$line" in
        workspace\>\>*|focusedmon\>\>*|openwindow\>\>*|closewindow\>\>*|movewindow\>\>*|createworkspace\>\>*|destroyworkspace\>\>*)
            print_state ;;
    esac
done
