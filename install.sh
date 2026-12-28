#!/usr/bin/env bash
# Pixel Sakura dotfiles installer (Arch Linux + Hyprland).
#
#   ./install.sh               everything: asks for your password once, then only
#                              "editor shortcuts?", one question per extra app, "backup kernel?", "boot menu too?" and "reboot now?"
#   ./install.sh --ask         asks before each step
#   ./install.sh --all         everything except the editor shortcuts, extra apps, backup kernel and boot menu (rEFInd), no questions
#   ./install.sh packages dotfiles themes ...   only these steps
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
ADDONS_URL="https://github.com/SengQT"
# Optional apps, offered one by one. A new app needs only a line here: repo|name|what it does
APPS=(
    "pinboard|Pinboard|a sticky note for what you want to do (Super + N)"
    "days-left|Days Left|yearly dates with the days left (click the date at the bottom right, or Super + D)"
    "distraction-note|Distraction Note|write a distracting thought down and search it later (bottom left)"
    "focus|Focus|a countdown timer next to the clock (Super + Shift + F)"
)

pink=$'\e[38;5;218m'; dim=$'\e[2m'; bold=$'\e[1m'; reset=$'\e[0m'
say()  { printf '%s✿%s %s\n' "$pink" "$reset" "$*"; }
info() { printf '  %s%s%s\n' "$dim" "$*" "$reset"; }
ask()  { local a; read -rp "$(printf '%s?%s %s [Y/n] ' "$pink" "$reset" "$1")" a; [[ -z "$a" || "$a" =~ ^[Yy] ]]; }
ask_no() { local a; read -rp "$(printf '%s?%s %s [y/N] ' "$pink" "$reset" "$1")" a; [[ "$a" =~ ^[Yy] ]]; }

[[ $EUID -eq 0 ]] && { echo "Run this as your normal user, not root (it uses sudo when needed)."; exit 1; }
command -v pacman >/dev/null || { echo "This installer is for Arch Linux (pacman)."; exit 1; }

# ---------------------------------------------------------------------------
step_mirrors() {
    say "Fast Arch mirrors: ranks them by real download speed, re-ranked on every connect/wake"
    info "chooses from system/mirror-candidates (picked for Southeast Asia: edit it for your region)"
    sudo install -m755 "$REPO/system/sakura-mirror-rank" /usr/local/bin/sakura-mirror-rank
    sudo install -m644 "$REPO/system/mirror-candidates" /etc/pacman.d/mirror-candidates
    # lets update-check.sh run exactly this command as root, no arguments, without a password
    local rule; rule=$(mktemp)
    printf '%s ALL=(root) NOPASSWD: /usr/local/bin/sakura-mirror-rank ""\n' "$USER" > "$rule"
    if visudo -cf "$rule" >/dev/null; then
        sudo install -m440 "$rule" /etc/sudoers.d/sakura-mirror-rank
    else
        info "the sudo rule failed its syntax check, skipped (mirrors are then ranked only now)"
    fi
    rm -f "$rule"
    [[ -e /etc/pacman.d/mirrorlist.bak ]] || sudo cp /etc/pacman.d/mirrorlist /etc/pacman.d/mirrorlist.bak
    sudo /usr/local/bin/sakura-mirror-rank >/dev/null || info "couldn't rank now (offline?), mirrorlist unchanged"
}

step_packages() {
    say "Updating the system and installing packages from packages.txt"
    local skip='^$'
    # Arch's `rust` package already gives cargo, and conflicts with rustup
    pacman -Q rust >/dev/null 2>&1 && skip='^rustup$'
    mapfile -t pkgs < <(grep -vE '^\s*(#|$)' "$REPO/packages.txt" | grep -vE "$skip")
    # -Syu: Arch only supports installing on an up-to-date system (no partial upgrades)
    sudo pacman -Syu --needed --noconfirm "${pkgs[@]}"
    sudo systemctl enable bluetooth.service   # Bluetooth in the bar (blueman)
}

# a Rust toolchain for the cargo steps (the rustup package has none until one is picked)
ensure_rust() {
    if pacman -Q rust >/dev/null 2>&1; then return 0; fi   # cargo from Arch's rust package
    command -v rustup >/dev/null || sudo pacman -S --needed --noconfirm rustup
    rustup toolchain list | grep -q . || rustup default stable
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

# add LINE to ~/.bashrc unless it is already there
bashrc_line() {
    grep -qxF "$1" "$HOME/.bashrc" 2>/dev/null || { printf '\n%s\n' "$1" >> "$HOME/.bashrc"; info "added $2 to ~/.bashrc"; }
}

step_dotfiles() {
    say "Linking config files into ~/.config"
    while IFS= read -r -d '' f; do
        link "$f" "$HOME/.config/${f#"$REPO/config/"}"
    done < <(find "$REPO/config" \( -path '*/rust' -o -name __pycache__ \) -prune -o -type f -print0)
    while IFS= read -r -d '' f; do
        link "$f" "$HOME/.local/${f#"$REPO/local/"}"
    done < <(find "$REPO/local" -type f -print0)
    gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
    # fastfetch greeting in new kitty windows
    bashrc_line '[ -f ~/.config/fastfetch/kitty-greeting.sh ] && . ~/.config/fastfetch/kitty-greeting.sh' "the fastfetch greeting"
    # the bar, dock, launcher, terminal and window borders read the theme through this link
    [[ -e "$HOME/.config/sakura-themes/current" ]] || ln -sfn pixel-sakura "$HOME/.config/sakura-themes/current"
    if (( BACKED_UP > 0 )); then say "Old files saved in $BACKUP"; else info "nothing to back up"; fi
}

gpu_names() {
    local node driver
    for node in /sys/class/drm/renderD*; do
        [[ -e $node/device/driver ]] || continue
        driver=$(basename "$(readlink -f "$node/device/driver")")
        case $driver in virtio* | vmwgfx | vboxvideo | qxl | bochs* | vgem | vkms) ;; *) echo "$driver" ;; esac
    done
}

step_gpu() {
    say "Graphics: full effects, drawn by the graphics card"
    if [[ -e "$HOME/.config/sakura-themes/no-gpu" ]]; then
        rm "$HOME/.config/sakura-themes/no-gpu"
        rm -f "$HOME/.config/sakura-themes/no-animation"
    fi
    info "no graphics card, or too slow? ./install.sh nogpu"
}

step_nogpu() {
    say "Graphics: light version, for a computer without a graphics card"
    mkdir -p "$HOME/.config/sakura-themes"
    touch "$HOME/.config/sakura-themes/no-gpu" "$HOME/.config/sakura-themes/no-animation"
    info "no blur, shadows, window animations or moving wallpapers"
    info "full effects again: ./install.sh gpu"
}

step_graphics() {
    local found
    found=$(gpu_names | sort -u | paste -sd' ')
    if [[ -n $found ]]; then
        info "found a graphics card: $found"
        if [[ $mode == ask ]] && ! ask "Use the full effects? (n = light version)"; then step_nogpu; else step_gpu; fi
    else
        info "found no graphics card that can draw effects"
        if [[ $mode == ask ]] && ! ask "Use the light version? (n = full effects)"; then step_gpu; else step_nogpu; fi
    fi
}

step_editors() {
    say "Editor shortcuts: code, cursor and antigravity open the current folder, then close the terminal"
    [[ ${EDITORS_OK:-} ]] || ask_no "Close the terminal when you open an editor from it?" || { info "skipped"; return 0; }
    link "$REPO/config/bash/editors.sh" "$HOME/.config/bash/editors.sh"
    bashrc_line '[ -f ~/.config/bash/editors.sh ] && . ~/.config/bash/editors.sh' "the editor shortcuts"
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

step_themes() {
    say "Getting the theme wallpapers and making their animated versions (a few minutes)"
    local t
    for t in $("$HOME/.config/sakura-themes/sakura-theme" --list); do
        # all at once; one that fails is made again the first time it is picked
        { "$HOME/.config/sakura-themes/sakura-theme" --prepare "$t" >/dev/null 2>&1 && info "$t ready" \
            || info "$t: still picture for now, made animated the first time you pick it"; } &
    done
    wait
}

step_greeter() {
    say "Installing the SDDM login screen (sddm-astronaut-theme)"
    fetch_astronaut
    local dst=/usr/share/sddm/themes/sddm-astronaut-theme
    sudo rm -rf "$dst"
    sudo cp -r "$CACHE/sddm-astronaut-theme" "$dst"
    sudo sed -i 's|^ConfigFile=.*|ConfigFile=Themes/pixel_sakura.conf|' "$dst/metadata.desktop"
    sudo cp -r "$dst/Fonts/"* /usr/share/fonts/
    printf '[Theme]\nCurrent=sddm-astronaut-theme\n' | sudo tee /etc/sddm.conf >/dev/null
    sudo mkdir -p /etc/sddm.conf.d
    printf '[General]\nInputMethod=qtvirtualkeyboard\n' | sudo tee /etc/sddm.conf.d/virtualkbd.conf >/dev/null
    # Wayland login screen (weston kiosk) instead of Xorg: it exits after login, where Xorg stayed
    # running all session (~150 MB). Undo: sudo rm /etc/sddm.conf.d/10-wayland.conf
    # Hybrid NVIDIA laptops: glvnd hands weston 16+ NVIDIA's EGL, which renders on the dGPU and
    # can't show it on the iGPU's built-in panel (blank greeter). Force Mesa's EGL there.
    local env=
    if [ -e /usr/share/glvnd/egl_vendor.d/10_nvidia.json ] &&
       grep -lx connected /sys/class/drm/card*-eDP-*/status 2>/dev/null | head -1 |
         sed -E 's|-eDP-[^/]*/status$|/device/driver|' | xargs -r readlink -f | grep -qv nvidia; then
        env='env __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json '
    fi
    printf '[General]\nDisplayServer=wayland\n\n[Wayland]\nCompositorCommand=%sweston --shell=kiosk\n' "$env" | sudo tee /etc/sddm.conf.d/10-wayland.conf >/dev/null
    # -f replaces whatever display manager was enabled before (gdm, cosmic-greeter, ...)
    sudo systemctl enable -f sddm
    info "SDDM will be your login screen after the next reboot."
    step_loginlooks
    info "Preview now: sddm-greeter-qt6 --test-mode --theme $dst"
}

step_loginlooks() {
    say "Login screen: the look of the theme you use, updated at every boot"
    local dst=/usr/share/sddm/themes/sddm-astronaut-theme switch="$HOME/.config/sakura-themes/sakura-theme" out
    local current="$HOME/.config/sakura-themes/current"
    [[ -f $dst/Themes/pixel_sakura.conf ]] || { info "skipped: run ./install.sh greeter first"; return 0; }
    [[ -x $switch ]] || { info "skipped: run ./install.sh dotfiles themes loginlooks"; return 0; }
    out=$(mktemp -d)
    "$switch" --login-looks "$dst/Themes/pixel_sakura.conf" "$out" || {
        rm -r "$out"
        info "skipped: couldn't make the looks, run ./install.sh dotfiles themes loginlooks"
        return 0
    }
    if compgen -G "$out/Backgrounds/*" >/dev/null; then
        sudo install -m644 -t "$dst/Backgrounds" "$out"/Backgrounds/*
    fi
    sudo install -m644 -t "$dst/Themes" "$out"/Themes/*
    rm -r "$out"
    sudo install -m755 "$REPO/system/sakura-login-theme" /usr/local/bin/sakura-login-theme
    sudo ln -sfn sakura-look-pixel-sakura.conf "$dst/Themes/sakura-login.conf"
    sudo /usr/local/bin/sakura-login-theme "$current" || info "the login screen shows Pixel Sakura for now"
    sed "s|@CURRENT@|$current|" "$REPO/system/sakura-login-theme.service" | sudo tee /etc/systemd/system/sakura-login-theme.service >/dev/null
    sudo sed -i 's|^ConfigFile=.*|ConfigFile=Themes/sakura-login.conf|' "$dst/metadata.desktop"
    sudo systemctl daemon-reload
    sudo systemctl enable sakura-login-theme.service
}

step_dock() {
    say "Setting up the dock's pinned apps"
    mkdir -p "$HOME/.cache"
    if [[ -f "$HOME/.cache/nwg-dock-pinned" ]]; then
        cp "$HOME/.cache/nwg-dock-pinned" "$HOME/.cache/nwg-dock-pinned.bak"
        info "old pinned list saved as ~/.cache/nwg-dock-pinned.bak"
    fi
    # copied (not linked): the dock rewrites this file when you pin/unpin.
    # Only apps that are installed: the list is the author's, yours may differ
    local app dirs=(/usr/share/applications "$HOME/.local/share/applications" /var/lib/flatpak/exports/share/applications)
    : > "$HOME/.cache/nwg-dock-pinned"
    while read -r app; do
        [[ -n $app ]] || continue
        for d in "${dirs[@]}"; do
            [[ -f $d/$app.desktop ]] && { echo "$app" >> "$HOME/.cache/nwg-dock-pinned"; break; }
        done
    done < "$REPO/dock/pinned"
    info "pinned: $(paste -sd' ' "$HOME/.cache/nwg-dock-pinned")"
}

# build_rust <Cargo.toml dir under config/> <binary> <what falls back without it>
build_rust() {
    cargo build --release --manifest-path "$REPO/config/$1/Cargo.toml"
    mkdir -p "$HOME/.local/bin"
    install -m 755 "$REPO/config/$1/target/release/$2" "$HOME/.local/bin/$2"
    info "installed ~/.local/bin/$2 ($3)"
}

step_lyrics() {
    say "Building sakura-lyrics (the Rust lyrics panel) with cargo"
    ensure_rust
    build_rust sakura-music/rust/app sakura-lyrics "sakura-run falls back to lyrics.py without it"
}

step_wifi() {
    say "Building sakura-wifi (the Rust Wi-Fi panel) with cargo"
    ensure_rust
    build_rust waybar/rust/app sakura-wifi "the bar falls back to wifi-menu.py without it"
}

step_term() {
    say "Building the Rust Super+\` terminal toggle and Super+T theme carousel with cargo"
    ensure_rust
    build_rust hypr/rust/app sakura-term "Super+\` falls back to term-toggle.py without it"
    build_rust sakura-themes/rust/app sakura-theme-picker "Super+T falls back to picker.py without it"
}

step_updatecheck() {
    say "Update check: after every pacman update, tests that the next boot should reach the desktop"
    sudo install -Dm755 "$REPO/system/update-check" /usr/local/bin/update-check
    sudo install -Dm644 "$REPO/system/zz-update-check.hook" /etc/pacman.d/hooks/zz-update-check.hook
    info "run it any time with: sudo update-check"
}

# print the linux preset $1 rewritten for linux-lts; fails if an image name wouldn't change,
# because the LTS build would then overwrite the main kernel's image
lts_preset() {
    local out paths='_(kver|kerneldest|image|uki)='
    out=$(sed -E "s/'linux'/'linux-lts'/; /$paths/s/-linux/-linux-lts/g" "$1")
    if grep -E "^[^#]*$paths" "$1" | grep -qxFf - <(printf '%s\n' "$out"); then return 1; fi
    printf '%s\n' "$out"
}

step_lts() {
    say "Backup kernel: linux-lts, to pick in the boot menu if a new kernel won't start"
    [[ ${LTS_OK:-} ]] || ask_no "Install the LTS kernel next to your current one?" || { info "skipped"; return 0; }
    local pkgs=(linux-lts) main=/etc/mkinitcpio.d/linux.preset lts=/etc/mkinitcpio.d/linux-lts.preset tmp d
    # -Q also matches "provides", so compare the name
    [[ "$(pacman -Qq nvidia-open 2>/dev/null)" == nvidia-open ]] && pkgs+=(nvidia-open-lts)
    pacman -Q dkms >/dev/null 2>&1 && pkgs+=(linux-lts-headers)   # dkms drivers are built per kernel
    # before the install: pacman builds the boot image from this preset
    if [[ -f $main && ! -e $lts && ! -e $lts.pacsave ]]; then
        tmp=$(mktemp)
        if ! lts_preset "$main" > "$tmp"; then
            rm -f "$tmp"
            info "skipped: $main uses custom image names, write $lts yourself first"
            return 0
        fi
        sudo install -m644 "$tmp" "$lts"; rm -f "$tmp"
    fi
    sudo pacman -S --needed --noconfirm "${pkgs[@]}"
    # the sakura rEFInd menu lists fixed entries, so it has to be written again
    for d in /boot /efi /boot/efi; do
        if { sudo find "$d" -maxdepth 5 -path '*refind/themes/sakura/entries.conf' 2>/dev/null || true; } | grep -q .; then
            "$REPO/refind/install-refind-theme.sh"; return 0
        fi
    done
    info "GRUB: run sudo grub-mkconfig -o /boot/grub/grub.cfg. systemd-boot finds .efi images itself; plain images need an entry in loader/entries"
}

addon() {
    if [[ -e "$HOME/.config/quickshell/$1/hypr.lua" ]]; then info "already installed"; return 0; fi
    [[ -d "$CACHE/$1/.git" ]] || GIT_TERMINAL_PROMPT=0 git clone -q --depth 1 "$ADDONS_URL/$1" "$CACHE/$1" || return 1
    "$CACHE/$1/install.sh"
}

# dashes don't matter: daysleft and days-left are the same app
find_app() {
    local app
    for app in "${APPS[@]}"; do
        IFS='|' read -r app_repo app_name app_about <<<"$app"
        [[ ${app_repo//-/} != "${1//-/}" ]] || return 0
    done
    return 1
}

install_app() {
    find_app "$1" || return 1
    say "$app_name: $app_about"
    addon "$app_repo" || { info "couldn't add $app_name, try again later: ./install.sh $app_repo"; return 1; }
}

write_root_file() { sudo mkdir -p "$(dirname "$1")"; sudo tee "$1" >/dev/null; }

step_quietboot() {
    say "Quiet start: Tailscale and Bluetooth start off, reflector waits until you've logged in"
    local bt=/etc/bluetooth/main.conf
    if command -v tailscale >/dev/null; then
        printf '[Service]\nExecStartPost=-/usr/bin/timeout 10 /usr/bin/tailscale down\n' |
            write_root_file /etc/systemd/system/tailscaled.service.d/start-off.conf
        info "Tailscale: off at every start, its bar button turns it on"
    fi
    if [[ -f $bt ]]; then
        sudo sed -Ei 's/^#?AutoEnable=.*/AutoEnable=false/' "$bt"
        if grep -q '^AutoEnable=false' "$bt"; then
            info "Bluetooth: off at every start, right-click its bar icon to turn it on"
        else
            info "Bluetooth: skipped, no AutoEnable line in $bt"
        fi
    fi
    if systemctl is-enabled --quiet reflector.service 2>/dev/null; then
        printf '[Unit]\nAfter=graphical.target\n' |
            write_root_file /etc/systemd/system/reflector.service.d/after-desktop.conf
        sudo systemctl disable reflector.service
        sudo systemctl add-wants "user@$(id -u).service" reflector.service
        info "reflector: runs after login, so slow Wi-Fi can't hold up the desktop"
    fi
    sudo systemctl daemon-reload
}

dns_works() {
    local _
    for _ in 1 2 3; do
        if timeout 8 resolvectl query --cache=no archlinux.org >/dev/null 2>&1; then return 0; fi
    done
    return 1
}

step_privacy() {
    say "Public Wi-Fi privacy: a random Wi-Fi address per network and encrypted DNS"
    local iwd=/etc/iwd/main.conf dns=/etc/systemd/resolved.conf.d/privacy.conf
    if systemctl is-active --quiet iwd.service; then
        if sudo grep -qs '^AddressRandomization=' "$iwd"; then
            sudo sed -i 's/^AddressRandomization=.*/AddressRandomization=network/' "$iwd"
        elif sudo grep -qs '^\[General\]' "$iwd"; then
            sudo sed -i '/^\[General\]/a AddressRandomization=network' "$iwd"
        else
            sudo mkdir -p "${iwd%/*}"
            printf '\n[General]\nAddressRandomization=network\n' | sudo tee -a "$iwd" >/dev/null
        fi
        info "Wi-Fi: random address from the next restart; networks may ask you to log in again"
    else
        info "Wi-Fi: skipped, iwd isn't running"
    fi
    systemctl is-active --quiet systemd-resolved.service || { info "DNS: skipped, systemd-resolved isn't running"; return 0; }
    dns_works || { info "DNS: skipped, lookups don't work right now (offline?)"; return 0; }
    printf '%s\n' '[Resolve]' 'DNS=1.1.1.1#cloudflare-dns.com 9.9.9.9#dns.quad9.net' 'Domains=~.' \
        'DNSOverTLS=yes' 'LLMNR=no' 'MulticastDNS=no' | write_root_file "$dns"
    if sudo systemctl restart systemd-resolved.service && dns_works; then
        info "DNS: encrypted, through Cloudflare or Quad9"
        info "if a Wi-Fi login page won't open: sudo rm $dns && sudo systemctl restart systemd-resolved"
    else
        sudo rm "$dns"
        sudo systemctl restart systemd-resolved.service
        info "DNS: this network blocks encrypted DNS, setting removed again"
    fi
}

step_refind() {
    say "Boot menu: rEFInd with the Pixel Sakura theme (Arch, its LTS kernel and Windows only)"
    echo "  This changes your boot loader. It is optional and safe to skip."
    echo "  It runs refind-install, which puts rEFInd first in the UEFI boot order."
    [[ ${REFIND_OK:-} ]] || ask "Continue with rEFInd?" || { info "skipped"; return 0; }
    sudo pacman -S --needed --noconfirm refind
    local roots=() d
    for d in /boot /efi /boot/efi; do [[ -d "$d" ]] && roots+=("$d"); done
    if ! { sudo find "${roots[@]}" -maxdepth 4 -path '*refind/refind.conf' 2>/dev/null || true; } | grep -q .; then
        sudo refind-install
    fi
    "$REPO/refind/install-refind-theme.sh"
}

# ---------------------------------------------------------------------------
ALL=(mirrors packages dotfiles graphics wallpaper themes greeter dock lyrics wifi term updatecheck)
steps=()
mode=steps
if [[ $# -eq 0 ]]; then
    mode=full
    printf '\n%s%s  Pixel Sakura dotfiles%s\n\n' "$bold" "$pink" "$reset"
    info "Installs everything: packages, configs, wallpapers, login screen, dock, Rust apps."
    info "Takes 10-20 minutes. Your old configs are moved to ~/.config-backup-<date>/."
    echo
    steps=("${ALL[@]}")
elif [[ "$1" == "--ask" ]]; then
    mode=ask
    printf '\n%s%s  Pixel Sakura dotfiles%s\n\n' "$bold" "$pink" "$reset"
    ask "Rank the Arch mirrors by speed, and re-rank them on every connect/wake?" && steps+=(mirrors)
    ask "Update the system and install packages (pacman)?" && steps+=(packages)
    ask "Link configs (Hyprland, Waybar, dock, ...)?"    && steps+=(dotfiles graphics)
    ask "Download the sakura wallpapers?"                && steps+=(wallpaper)
    ask "Download the other themes' wallpapers and animate them (a few minutes)?" && steps+=(themes)
    ask "Install the sakura login screen (SDDM)?"        && steps+=(greeter)
    ask "Set up the dock's pinned apps?"                 && steps+=(dock)
    ask "Build the Rust lyrics panel (needs Rust/cargo)?" && steps+=(lyrics)
    ask "Build the Rust Wi-Fi panel (needs Rust/cargo)?"  && steps+=(wifi)
    ask "Build the Rust terminal toggle and theme carousel (needs Rust/cargo)?" && steps+=(term)
    ask "Check after every pacman update that the desktop will still start?" && steps+=(updatecheck)
    ask_no "Close the terminal when you open code, cursor or antigravity from it? (optional)" && { steps+=(editors); EDITORS_OK=1; }
    for app in "${APPS[@]}"; do
        IFS='|' read -r app_repo app_name app_about <<<"$app"
        ask_no "Add $app_name: $app_about? (optional)" && steps+=("$app_repo")
    done
    ask_no "Install the LTS kernel as a backup? (optional, adds a boot entry)" && { steps+=(lts); LTS_OK=1; }
    ask_no "Install the rEFInd boot menu theme? (optional, changes your boot loader)" && { steps+=(refind); REFIND_OK=1; }
elif [[ "$1" == "--all" ]]; then
    steps=("${ALL[@]}")
else
    steps=("$@")
fi

for s in "${steps[@]}"; do
    declare -F "step_$s" >/dev/null || find_app "$s" || { echo "Unknown step: $s"; exit 1; }
done

# ask for the password once and keep sudo alive while cargo builds (they take minutes)
sudo -v
while sudo -n true 2>/dev/null; do sleep 50; done &
SUDO_KEEPALIVE=$!
trap 'kill "$SUDO_KEEPALIVE" 2>/dev/null' EXIT

failed_app=""
for s in "${steps[@]}"; do
    if declare -F "step_$s" >/dev/null; then "step_$s"; else install_app "$s" || failed_app=1; fi
done
[[ $mode != steps || ! $failed_app ]] || exit 1

echo
say "Done!"
if [[ $mode == full ]]; then
    echo
    echo "  Optional: code, cursor and antigravity close the terminal once the editor opens; add it later with ./install.sh editors"
    if ask_no "Add the editor shortcuts too?"; then EDITORS_OK=1 step_editors; fi
    echo
    echo "  Optional apps; add one later with ./install.sh <name>: ${APPS[*]%%|*}"
    for app in "${APPS[@]}"; do
        IFS='|' read -r app_repo app_name app_about <<<"$app"
        if ask_no "Add $app_name: $app_about?"; then
            install_app "$app_repo" || true
        fi
    done
    echo
    echo "  Optional: the LTS kernel as a backup if a new kernel won't start; add it later with ./install.sh lts"
    if ask_no "Install the LTS kernel too?"; then LTS_OK=1 step_lts; fi
    echo
    echo "  Optional: the rEFInd boot menu with the Pixel Sakura theme. It replaces your boot"
    echo "  loader's menu (Arch + Windows entries). Safe to skip; add it later with ./install.sh refind"
    if ask_no "Install the rEFInd boot menu too?"; then REFIND_OK=1 step_refind; fi
    echo
    if ask "Reboot now to start using it?"; then systemctl reboot; fi
fi
say "Reboot (or log out and back in) to see everything."
