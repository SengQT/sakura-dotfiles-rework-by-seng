#!/usr/bin/env bash
# Music visualizer for the desktop clock (waybar custom/visualizer).
# cava prints one line per frame like "0;3;7;5;...". We turn each level 0-7 into a
# bar glyph ▁▂▃▄▅▆▇█ and print it. When everything is silent we print an empty line,
# which makes waybar hide the module.
command -v cava >/dev/null || exit 0
conf="$HOME/.config/waybar/cava.conf"
bars=(▁ ▂ ▃ ▄ ▅ ▆ ▇ █)
sedexpr="s/;/ /g"
for i in {0..7}; do sedexpr+=";s/$i/${bars[$i]}/g"; done

trap 'kill 0' EXIT
cava -p "$conf" | sed -u "$sedexpr" | while IFS= read -r line; do
    if [[ "${line//[▁ ]/}" == "" ]]; then
        echo ""            # silence -> hide
    else
        echo "$line"
    fi
done
