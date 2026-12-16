# Move pinned apps

nwg-dock-hyprland 0.4.11 cannot reorder pinned apps. Drag-and-drop was tried and abandoned: on Hyprland/layer-shell GTK3 never delivers the drop, so the drag sticks and eats clicks.

`move-pinned.patch` adds **Move left / Move right** to the right-click menu of a pinned app.

    git clone --branch v0.4.11 https://github.com/nwg-piotr/nwg-dock-hyprland && cd nwg-dock-hyprland
    git apply /path/to/move-pinned.patch && go build -o ~/.local/bin/nwg-dock-hyprland .

`config/hypr/scripts/dock.sh` prefers `~/.local/bin`; delete the binary there for the stock dock.
