#!/usr/bin/env bash
# Simple power menu using wofi.
# power-menu.sh restart|shutdown: only asks to confirm that one action (Super+Shift+R / X).
pkill -x wofi && exit 0

# Enter confirms, Esc cancels; typed text plus Enter is not a yes.
confirm() {
    [ "$(printf '%s\n' "$1" | wofi --dmenu --prompt "Enter to $2 · Esc to cancel" \
        --width 360 --height 120 --cache-file /dev/null)" = "$1" ]
}
case "${1:-}" in
    restart)  confirm "󰜉  Restart" restart && systemctl reboot; exit 0 ;;
    shutdown) confirm "󰐥  Shut down" "shut down" && systemctl poweroff; exit 0 ;;
esac

choice=$(printf '%s\n' \
    "󰒲  Suspend" \
    "󰍃  Log out" \
    "󰜉  Restart" \
    "󰐥  Shut down" |
    wofi --dmenu --prompt "Power" --width 260 --height 230 --cache-file /dev/null) || exit 0

case "$choice" in
    *Suspend)    systemctl suspend ;;
    *"Log out")  hyprctl dispatch 'hl.dsp.exit()' ;;
    *Restart)    systemctl reboot ;;
    *"Shut down") systemctl poweroff ;;
esac
