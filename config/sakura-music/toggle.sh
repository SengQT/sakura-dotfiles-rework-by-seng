#!/usr/bin/env bash
# Turn the music panels on/off (remembered across reboots; music.sh reads the flags).
#   toggle.sh cava     Super+Shift+P   the visualizer bars
#   toggle.sh lyrics   Super+Shift+L   the lyrics panel
#   toggle.sh          Super+Shift+M  both (any on -> both off; both off -> both on)
state="${XDG_STATE_HOME:-$HOME/.local/state}"
cava="$state/sakura-cava.off" lyrics="$state/sakura-lyrics.off"
mkdir -p "$state"
# the old single switch (before cava and lyrics were separate) means both off
[[ -e "$state/sakura-music.off" ]] && { touch "$cava" "$lyrics"; rm -f "$state/sakura-music.off"; }

note() { notify-send -a "Music" -i audio-x-generic "$1" "$2"; }
flip() {   # flip <flag> <name>
    if [[ -e "$1" ]]; then rm -f "$1"; note "$2 on" "Shows while music is playing."
    else touch "$1"; note "$2 off" "Press $3 to bring it back."; fi
}
case "${1:-both}" in
    cava)   flip "$cava" "Visualizer" "Super+Shift+P" ;;
    lyrics) flip "$lyrics" "Lyrics" "Super+Shift+L" ;;
    both)
        if [[ -e "$cava" && -e "$lyrics" ]]; then
            rm -f "$cava" "$lyrics"; note "Visualizer & lyrics on" "They'll appear while music is playing."
        else
            touch "$cava" "$lyrics"; note "Visualizer & lyrics off" "Press Super+Shift+M to bring them back."
        fi ;;
    *) echo "usage: $0 [cava|lyrics|both]" >&2; exit 1 ;;
esac
