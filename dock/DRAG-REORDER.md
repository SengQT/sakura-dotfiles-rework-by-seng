# Drag-to-reorder pinned apps

nwg-dock-hyprland 0.4.11 has no drag-and-drop. `drag-reorder.patch` adds it.

    git clone --branch v0.4.11 https://github.com/nwg-piotr/nwg-dock-hyprland && cd nwg-dock-hyprland
    git apply /path/to/drag-reorder.patch && go build -o ~/.local/bin/nwg-dock-hyprland .

`config/hypr/scripts/dock.sh` prefers `~/.local/bin`; delete the binary there for the stock dock.
