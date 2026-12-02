#!/usr/bin/env bash
# Nudge the lyrics timing of the current song (saved per song by sakura-lyrics).
#   lyrics-sync.sh sooner   lyrics come 0.5 s earlier   (Super+Shift+])
#   lyrics-sync.sh later    lyrics come 0.5 s later     (Super+Shift+[)
#   lyrics-sync.sh reset    back to lrclib's timing     (Super+Shift+\)
f="${XDG_RUNTIME_DIR:-$HOME/.cache/sakura-lyrics}/sakura-lyrics.nudge"
case "$1" in
    sooner) echo "+500" >>"$f" ;;
    later)  echo "-500" >>"$f" ;;
    reset)  echo "0"    >>"$f" ;;
    *) echo "usage: $0 sooner|later|reset" >&2; exit 1 ;;
esac
