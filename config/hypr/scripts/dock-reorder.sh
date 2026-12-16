#!/usr/bin/env bash
# Reorder pinned dock apps: pick an app, then where to move it. nwg-dock-hyprland has no drag-and-drop.
f=$HOME/.cache/nwg-dock-pinned
mapfile -t a < "$f"
pick=$(printf '%s\n' "${a[@]}" | wofi --dmenu -p "Move which?") || exit 0
dir=$(printf 'left\nright\nfirst\nlast\n' | wofi --dmenu -p "$pick →") || exit 0
for i in "${!a[@]}"; do [[ ${a[i]} == "$pick" ]] && idx=$i; done
n=${#a[@]}; new=$idx
case $dir in left) ((new=idx>0?idx-1:0));; right) ((new=idx<n-1?idx+1:n-1));; first) new=0;; last) new=$((n-1));; esac
unset 'a[idx]'; a=("${a[@]}")
a=("${a[@]:0:new}" "$pick" "${a[@]:new}")
printf '%s\n' "${a[@]}" > "$f"
exec "$HOME/.config/hypr/scripts/dock.sh" restart
