#!/usr/bin/env bash
# Windows-style switcher.
#   super-tab.sh next   -> step to the next window
#   super-tab.sh prev   -> step to the previous window
#   super-tab.sh done   -> called when the modifier key is released; ends the cycle
# Windows are visited in a FIXED order (order they were opened), not most-recent.

state="${XDG_RUNTIME_DIR:-/tmp}/super-tab"

if [ "$1" = "done" ]; then
    [ -d "$state" ] || exit 0
    rm -rf "$state"
    exit 0
fi

step=1
[ "$1" = "prev" ] && step=-1

if [ ! -d "$state" ]; then
    # First press: snapshot the window list and start from the active window
    mkdir -p "$state"
    hyprctl clients | awk '
        /^Window / { addr = $2 }
        /^\tmapped:/ { mapped = $2 }
        /^\tworkspace:/ { ws = $2 }
        /^\tclass:/ { sub(/^\tclass: /, ""); class = $0 }
        /^\ttitle:/ { sub(/^\ttitle: /, ""); title = $0 }
        /^\tfocusHistoryID:/ {
            if (mapped == 1 && class != "")
                printf "%s\t%s\t%s\t%s\n", addr, ws, class, title
        }' > "$state/list"
    active=$(hyprctl activewindow | awk '/^Window /{ print $2; exit }')
    idx=$(awk -F'\t' -v a="$active" '$1 == a { print NR - 1; exit }' "$state/list")
    echo "${idx:-0}" > "$state/index"
fi

count=$(wc -l < "$state/list")
[ "$count" -eq 0 ] && { rm -rf "$state"; exit 0; }

idx=$(( ( $(cat "$state/index") + step + count ) % count ))
echo "$idx" > "$state/index"

addr=$(awk -F'\t' -v n="$((idx + 1))" 'NR == n { print $1 }' "$state/list")
hyprctl dispatch "hl.dsp.focus({ window = \"address:0x$addr\" })" >/dev/null
