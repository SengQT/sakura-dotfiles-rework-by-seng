#!/usr/bin/env bash
# Super+Shift+M: turn the music visualizer + lyrics on/off (remembered across reboots).
flag="${XDG_STATE_HOME:-$HOME/.local/state}/sakura-music.off"
mkdir -p "$(dirname "$flag")"
if [[ -e "$flag" ]]; then
    rm -f "$flag"
    notify-send -a "Music" -i audio-x-generic "Visualizer & lyrics on" "They'll appear while music is playing."
else
    touch "$flag"
    notify-send -a "Music" -i audio-x-generic "Visualizer & lyrics off" "Press Super+Shift+M to bring them back."
fi
