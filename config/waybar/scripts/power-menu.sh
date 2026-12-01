#!/usr/bin/env bash
# Simple power menu using wofi.
pkill -x wofi && exit 0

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
