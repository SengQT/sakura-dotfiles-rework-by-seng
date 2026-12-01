#!/usr/bin/env bash
# Shows the big cava visualizer + the lyrics panel only while music is playing.
# Started from hyprland.lua. Polls all MPRIS players twice a second.
DIR="$HOME/.config/sakura-music"

# Layout (pixels). Visualizer: wide band across the middle of the screen.
CAVA_TOP=330; CAVA_BOTTOM=110; CAVA_SIDES=60
# Lyrics: glass panel middle-left, not touching the edge.
LYR_LEFT=140; LYR_TOP=360; LYR_W=620; LYR_H=400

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
        python3 -u "$DIR/lyrics.py" >/dev/null 2>&1 &
}

stop() {
    pkill -f 'app-id=[s]akura-cava'
    pkill -f 'app-id=[s]akura-lyrics'
}

trap 'stop; exit 0' INT TERM
shown=0
while true; do
    if playerctl -a status 2>/dev/null | grep -qx Playing; then
        [[ $shown == 0 ]] && { start; shown=1; }
    else
        [[ $shown == 1 ]] && { stop; shown=0; }
    fi
    sleep 0.5
done
