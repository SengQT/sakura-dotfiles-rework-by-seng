#!/usr/bin/env bash
# Shows the big cava visualizer + the lyrics panel only while music is playing
# (and not switched off with Super+Shift+M -> toggle.sh).
# Started from hyprland.lua. Polls all MPRIS players twice a second.
DIR="$HOME/.config/sakura-music"

# Lyrics renderer: the Rust port (~/.local/bin/sakura-lyrics, ~10x less CPU) when installed,
# else the Python original. SAKURA_LYRICS=python forces Python (kill switch).
if [[ "${SAKURA_LYRICS:-}" != python ]] && command -v sakura-lyrics >/dev/null; then
    LYRICS_CMD=(sakura-lyrics)
else
    LYRICS_CMD=(python3 -u "$DIR/lyrics.py")
fi

# Lyrics frame rate: "auto" = the monitor's refresh rate (more can't be shown),
# or any number 1-240 (lower = less CPU). Capped at 240.
LYRICS_FPS=auto
if [[ "$LYRICS_FPS" == auto ]]; then
    LYRICS_FPS=$(hyprctl monitors | awk '/^\t[0-9]+x[0-9]+@/{split($1,r,"@"); f=r[2]+0; if(f>m)m=f} END{if(!m)m=60; printf "%d", m+0.5}')
fi
export SAKURA_LYRICS_FPS=$(( LYRICS_FPS > 240 ? 240 : (LYRICS_FPS < 1 ? 1 : LYRICS_FPS) ))

# Layout (pixels). Visualizer: wide band across the middle of the screen.
CAVA_TOP=330; CAVA_BOTTOM=110; CAVA_SIDES=60
# Lyrics: glass panel centred horizontally, just under the desktop clock.
LYR_TOP=330; LYR_W=620; LYR_H=400
# screen width in logical pixels (resolution / scale) -> centre the panel
SCREEN_W=$(hyprctl monitors | awk '/^\t[0-9]+x[0-9]+@/{split($1,r,/[x@]/); w=r[1]} /^\tscale:/{s=$2} END{if(!s)s=1; printf "%d", w/s}')
LYR_LEFT=$(( (${SCREEN_W:-1920} - LYR_W - 60) / 2 ))   # 60 = panel padding
# sakura-lyrics widens the panel (kitty remote control, this panel only) to fit long titles
export SAKURA_LYR_W=$LYR_W SAKURA_SCREEN_W=${SCREEN_W:-1920} SAKURA_LYR_PAD=60

start() {
    pgrep -f 'app-id=[s]akura-cava' >/dev/null || kitten panel --edge=center --layer=bottom \
        --app-id=sakura-cava --focus-policy=not-allowed \
        --margin-top=$CAVA_TOP --margin-bottom=$CAVA_BOTTOM \
        --margin-left=$CAVA_SIDES --margin-right=$CAVA_SIDES \
        -o background_opacity=0 -o font_size=8 -o window_padding_width=0 \
        -o cursor_shape=beam -o cursor_beam_thickness=0 \
        cava -p "$DIR/cava.conf" >/dev/null 2>&1 &
    sleep 0.15   # cava first, so the lyrics panel stacks on top of the bars
    pgrep -f 'app-id=[s]akura-lyrics' >/dev/null || kitten panel --edge=none --layer=bottom \
        --app-id=sakura-lyrics --focus-policy=not-allowed \
        --margin-left=$LYR_LEFT --margin-top=$LYR_TOP \
        --columns=${LYR_W}px --lines=${LYR_H}px \
        -o background=#2e3644 -o background_opacity=0.55 \
        -o font_size=15 -o window_padding_width=22 \
        -o cursor_shape=beam -o cursor_beam_thickness=0 \
        -o allow_remote_control=yes \
        "${LYRICS_CMD[@]}" >/dev/null 2>&1 &
}

stop() {
    pkill -f 'app-id=[s]akura-cava'
    pkill -f 'app-id=[s]akura-lyrics'
}

trap 'stop; exit 0' INT TERM
OFF_FLAG="${XDG_STATE_HOME:-$HOME/.local/state}/sakura-music.off"   # created by toggle.sh (Super+Shift+M)
shown=0
while true; do
    if [[ ! -e "$OFF_FLAG" ]] && playerctl -a status 2>/dev/null | grep -qx Playing; then
        [[ $shown == 0 ]] && { start; shown=1; }
    else
        [[ $shown == 1 ]] && { stop; shown=0; }
    fi
    sleep 0.5
done
