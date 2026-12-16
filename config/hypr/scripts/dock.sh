#!/usr/bin/env bash
# The dock (nwg-dock-hyprland): its one launch command.
#   dock.sh           start it (hyprland.lua, at login)
#   dock.sh restart   restart it if it runs: it only reads its CSS at start (sakura-theme, after a switch)
if [[ ${1:-} == restart ]]; then
    pkill -f '^nwg-dock-hyprland' || exit 0
    # wait for it to exit: a new dock started while the old one holds its lock just exits again
    for _ in {1..40}; do pgrep -f '^nwg-dock-hyprland' >/dev/null || break; sleep 0.05; done
    # start it through Hyprland, so it gets the session's environment, not this script's caller's
    exec hyprctl dispatch "hl.dsp.exec_cmd(\"$0\")" >/dev/null
fi
# ~/.local/bin holds a patched build with Move left/right in the pinned-app menu; delete it to get the stock dock back
PATH=$HOME/.local/bin:$PATH exec nwg-dock-hyprland -p bottom -i 44 -mb 10 -x -lp start -c "$HOME/.config/wofi/drun.sh"
