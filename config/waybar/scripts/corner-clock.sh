#!/usr/bin/env bash
# Corner clock (custom/corner-clock in corner-clock.jsonc): date + time while the active
# workspace has windows, i.e. while they cover the desktop clock; empty (hidden) otherwise.
# shortcut: any window counts, even a small floating one that leaves the desktop clock visible.

sock="$XDG_RUNTIME_DIR/hypr/$HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock"

print_state() {
    local windows
    windows=$(hyprctl activeworkspace | awk '/^\twindows:/ { print $2 }')
    if [ "${windows:-0}" -gt 0 ]; then
        date '+%a %d %b %Y   %I:%M %p'
    else
        echo
    fi
}

print_state
ncat -U "$sock" 2>/dev/null | while true; do
    # wake on Hyprland events, or at the next minute so the time stays right
    if read -r -t "$((60 - 10#$(date +%S)))" line; then
        case "$line" in
            workspace\>\>*|focusedmon\>\>*|openwindow\>\>*|closewindow\>\>*|movewindow\>\>*)
                print_state ;;
        esac
    elif [ $? -gt 128 ]; then
        print_state
    else
        break  # socket closed
    fi
done
