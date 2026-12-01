#!/usr/bin/env bash
# Pixel Sakura dotfiles installer (Arch Linux + Hyprland).
#
#   ./install.sh               interactive: asks before each step
#   ./install.sh --all         run every step except the boot menu (rEFInd)
#   ./install.sh packages dotfiles wallpaper greeter dock refind   pick steps
#
# Your existing config files are moved to ~/.config-backup-<date>/ before
# being replaced, so nothing is lost. Config files are SYMLINKED into this
# repo: edit them in place, then `git commit` here to save your changes.

set -euo pipefail

REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BACKUP="$HOME/.config-backup-$(date +%Y%m%d-%H%M%S)"
BACKED_UP=0
CACHE="$HOME/.local/share/sakura-dotfiles"
ASTRONAUT_URL="https://github.com/Keyitdev/sddm-astronaut-theme"
REFIND_THEME_URL="https://github.com/catppuccin/refind"

pink=$'\e[38;5;218m'; dim=$'\e[2m'; bold=$'\e[1m'; reset=$'\e[0m'
say()  { printf '%s✿%s %s\n' "$pink" "$reset" "$*"; }
info() { printf '  %s%s%s\n' "$dim" "$*" "$reset"; }
ask()  { local a; read -rp "$(printf '%s?%s %s [Y/n] ' "$pink" "$reset" "$1")" a; [[ -z "$a" || "$a" =~ ^[Yy] ]]; }

[[ $EUID -eq 0 ]] && { echo "Run this as your normal user, not root (it uses sudo when needed)."; exit 1; }
command -v pacman >/dev/null || { echo "This installer is for Arch Linux (pacman)."; exit 1; }

# ---------------------------------------------------------------------------
step_packages() {
    say "Installing packages from packages.txt"
    mapfile -t pkgs < <(grep -vE '^\s*(#|$)' "$REPO/packages.txt")
    sudo pacman -S --needed "${pkgs[@]}"
}

# link SRC -> DEST, backing up whatever was at DEST
link() {
    local src="$1" dest="$2"
    mkdir -p "$(dirname "$dest")"
    if [[ -L "$dest" && "$(readlink -f "$dest")" == "$(readlink -f "$src")" ]]; then
        return 0
    fi
    if [[ -e "$dest" || -L "$dest" ]]; then
        local rel="${dest#"$HOME"/}"
        mkdir -p "$BACKUP/$(dirname "$rel")"
        mv "$dest" "$BACKUP/$rel"
        BACKED_UP=$((BACKED_UP + 1))
        info "backed up ~/$rel"
    fi
    ln -s "$src" "$dest"
    info "linked ~/${dest#"$HOME"/}"
}

step_dotfiles() {
    say "Linking config files into ~/.config"
    while IFS= read -r -d '' f; do
        link "$f" "$HOME/.config/${f#"$REPO/config/"}"
    done < <(find "$REPO/config" -type f -print0)
    while IFS= read -r -d '' f; do
        link "$f" "$HOME/.local/${f#"$REPO/local/"}"
    done < <(find "$REPO/local" -type f -print0)
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
    if (( BACKED_UP > 0 )); then say "Old files saved in $BACKUP"; else info "everything was already linked"; fi
}

fetch_astronaut() {
    if [[ -d "$CACHE/sddm-astronaut-theme/.git" ]]; then
        git -C "$CACHE/sddm-astronaut-theme" pull --ff-only -q || true
    else
        mkdir -p "$CACHE"
        git clone -q --depth 1 "$ASTRONAUT_URL" "$CACHE/sddm-astronaut-theme"
    fi
}

step_wallpaper() {
    say "Getting the pixel sakura wallpapers"
    fetch_astronaut
    mkdir -p "$HOME/Pictures/wallpapers"
    cp "$CACHE/sddm-astronaut-theme/Backgrounds/pixel_sakura.gif" \
       "$CACHE/sddm-astronaut-theme/Backgrounds/pixel_sakura_static.png" \
       "$HOME/Pictures/wallpapers/"
    info "saved to ~/Pictures/wallpapers/"
}

step_greeter() {
    say "Installing the SDDM login screen (sddm-astronaut-theme, pixel_sakura style)"
    fetch_astronaut
    local dst=/usr/share/sddm/themes/sddm-astronaut-theme
    sudo rm -rf "$dst"
    sudo cp -r "$CACHE/sddm-astronaut-theme" "$dst"
    sudo sed -i 's|^ConfigFile=.*|ConfigFile=Themes/pixel_sakura.conf|' "$dst/metadata.desktop"
    sudo cp -r "$dst/Fonts/"* /usr/share/fonts/
    printf '[Theme]\nCurrent=sddm-astronaut-theme\n' | sudo tee /etc/sddm.conf >/dev/null
    sudo mkdir -p /etc/sddm.conf.d
    printf '[General]\nInputMethod=qtvirtualkeyboard\n' | sudo tee /etc/sddm.conf.d/virtualkbd.conf >/dev/null
    # -f replaces whatever display manager was enabled before (gdm, cosmic-greeter, ...)
    sudo systemctl enable -f sddm
    info "SDDM will be your login screen after the next reboot."
    info "Preview now: sddm-greeter-qt6 --test-mode --theme $dst"
}

step_dock() {
    say "Setting up the dock's pinned apps"
    mkdir -p "$HOME/.cache"
    if [[ -f "$HOME/.cache/nwg-dock-pinned" ]]; then
        cp "$HOME/.cache/nwg-dock-pinned" "$HOME/.cache/nwg-dock-pinned.bak"
        info "old pinned list saved as ~/.cache/nwg-dock-pinned.bak"
    fi
    # copied (not linked): the dock rewrites this file when you pin/unpin
    cp "$REPO/dock/pinned" "$HOME/.cache/nwg-dock-pinned"
    info "pinned: $(paste -sd' ' "$REPO/dock/pinned")"
}

step_refind() {
    say "Boot menu: rEFInd with the Catppuccin theme (Mocha)"
    echo "  This changes your boot loader. It is optional and safe to skip."
    echo "  It runs refind-install, which puts rEFInd first in the UEFI boot order."
    ask "Continue with rEFInd?" || { info "skipped"; return 0; }
    sudo pacman -S --needed refind
    sudo refind-install
    local esp
    esp="$(dirname "$(sudo find /boot /efi /boot/efi -maxdepth 3 -type f -name refind.conf 2>/dev/null | head -1)")"
    [[ -n "$esp" && "$esp" != "." ]] || { echo "  Couldn't find refind.conf — see README."; return 1; }
    local tmp; tmp="$(mktemp -d)"
    git clone -q --depth 1 "$REFIND_THEME_URL" "$tmp/catppuccin"
    sudo mkdir -p "$esp/themes"
    sudo rm -rf "$esp/themes/catppuccin"
    sudo cp -r "$tmp/catppuccin" "$esp/themes/catppuccin"
    rm -rf "$tmp"
    sudo sed -i 's/^timeout.*/timeout 20/' "$esp/refind.conf"
    sudo grep -q '^include themes/catppuccin/' "$esp/refind.conf" ||
        echo 'include themes/catppuccin/mocha.conf' | sudo tee -a "$esp/refind.conf" >/dev/null
    info "rEFInd installed in $esp (20 s menu, Catppuccin Mocha)."
}

# ---------------------------------------------------------------------------
ALL=(packages dotfiles wallpaper greeter dock)
steps=()
if [[ $# -eq 0 ]]; then
    printf '\n%s%s  Pixel Sakura dotfiles%s\n\n' "$bold" "$pink" "$reset"
    ask "Install packages (pacman)?"                     && steps+=(packages)
    ask "Link configs (Hyprland, Waybar, dock, ...)?"    && steps+=(dotfiles)
    ask "Download the sakura wallpapers?"                && steps+=(wallpaper)
    ask "Install the sakura login screen (SDDM)?"        && steps+=(greeter)
    ask "Set up the dock's pinned apps?"                 && steps+=(dock)
    ask "Install the rEFInd boot menu theme? (optional)" && steps+=(refind)
elif [[ "$1" == "--all" ]]; then
    steps=("${ALL[@]}")
else
    steps=("$@")
fi

for s in "${steps[@]}"; do
    declare -F "step_$s" >/dev/null || { echo "Unknown step: $s"; exit 1; }
    "step_$s"
done

echo
say "Done! Reboot (or log out and back in) to see everything."
