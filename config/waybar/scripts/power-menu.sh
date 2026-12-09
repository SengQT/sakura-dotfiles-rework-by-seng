#!/usr/bin/env bash
# Simple power menu using wofi.
# power-menu.sh restart|shutdown: only asks to confirm that one action (Super+Shift+R / X).
pkill -x wofi && exit 0
cd "$HOME/.config/wofi" || exit 1  # wofi resolves CSS @import from its cwd

# One line, no search bar: Enter confirms, Esc cancels (explained in the README).
confirm() {
    [ "$(printf '%s\n' "$1" | wofi --dmenu --hide-search --no-custom-entry -D content_halign=center -D valign=center \
        --width 220 --height 46 --cache-file /dev/null)" = "$1" ]
}
case "${1:-}" in
    restart)  confirm "󰜉  Restart" && systemctl reboot; exit 0 ;;
    shutdown) confirm "󰐥  Shut down" && systemctl poweroff; exit 0 ;;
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
