# ✿ Pixel Sakura — Hyprland dotfiles

A soft, misty cherry-blossom desktop for **Arch Linux + Hyprland**, built around the
*pixel_sakura* scene: animated wallpaper, a matching login screen, a frosted top bar,
a big desktop clock and a macOS-style dock.

![desktop](screenshots/desktop.png)

| Part | What it is | Tool |
|---|---|---|
| Wallpaper | Animated pixel sakura (GIF) | [awww](https://archlinux.org/packages/extra/x86_64/awww/) |
| Login screen | `pixel_sakura` style of sddm-astronaut-theme | [SDDM](https://github.com/sddm/sddm) + [sddm-astronaut-theme](https://github.com/Keyitdev/sddm-astronaut-theme) |
| Top bar | Frosted mist pills, sakura accents, notification bell in the middle | [Waybar](https://github.com/Alexays/Waybar) |
| Desktop clock | Big time with the date + year underneath, sits on the wallpaper | Waybar (2nd instance) |
| Dock | Bottom centre, pinned apps · divider · recently opened apps | [nwg-dock-hyprland](https://github.com/nwg-piotr/nwg-dock-hyprland) |
| Notifications | Pop up top-middle, panel with close buttons + **Clear All** | [SwayNotificationCenter](https://github.com/ErikReider/SwayNotificationCenter) |
| App launcher | Slate + pink | [wofi](https://hg.sr.ht/~scoopta/wofi) |
| Terminal | "Pixel Sakura" colour scheme | [kitty](https://sw.kovidgoyal.net/kitty/) |
| Boot menu *(optional)* | rEFInd, minimal sakura theme: soft gradient, flat slate logos, frosted card with a drop shadow on the selection, its name (ARCHLINUX / WINDOWS) in the bottom centre, slate restart + shut-down buttons, no firmware/"BIOS" button | [rEFInd](https://www.rodsbooks.com/refind/) |

**Palette** (taken from the wallpaper)

| | | |
|---|---|---|
| Mist `#f2f2f0` | Slate `#3d495b` | Steel `#697f90` |
| Sakura `#f4a7b9` | Branch `#5c5f86` | Sun `#f4a08a` |

---

## Requirements

- **Arch Linux** (or an Arch-based distro using `pacman`)
- **Hyprland 0.57 or newer** — this config uses Hyprland's **Lua** config format
  (`hyprland.lua`). Older Hyprland versions only read `hyprland.conf` and won't load it.
- A **UEFI** machine if you want the optional rEFInd boot menu
- Internet access (the installer downloads the login-screen theme and wallpapers)

Every package comes from the official repos (`core`/`extra`) — no AUR helper needed.
The full list is in [`packages.txt`](packages.txt).

---

## Install on a new PC — step by step

### 1. Install Arch + Hyprland

Do a normal Arch install. The easiest way is `archinstall`:
pick **Desktop → Hyprland** as the profile, and **NetworkManager** for networking.
Reboot and log in once so you have a working user account.

### 2. Get this repo

```bash
sudo pacman -S --needed git
git clone https://github.com/SengQT/sakura-dotfiles-rework-by-seng.git ~/sakura-dotfiles
cd ~/sakura-dotfiles
```

> Keep the folder at `~/sakura-dotfiles` (or anywhere you like, but **don't delete it
> afterwards**) — your config files will be *links* into this folder.

### 3. Run the installer

```bash
./install.sh
```

It asks before every step — press **Enter** for yes, **n** to skip:

| Step | What it does |
|---|---|
| **Packages** | `pacman -S` everything in `packages.txt` |
| **Configs** | Links every file in `config/` into `~/.config/` (and the dock divider into `~/.local/share/`). Anything already there is **moved** to `~/.config-backup-<date>/` first, so nothing is lost. |
| **Wallpapers** | Downloads `pixel_sakura.gif` + `pixel_sakura_static.png` into `~/Pictures/wallpapers/` |
| **Login screen** | Installs sddm-astronaut-theme, selects the `pixel_sakura` style, and makes **SDDM** your login screen (replacing GDM / cosmic-greeter / whatever you had) |
| **Dock** | Copies the pinned-apps list to `~/.cache/nwg-dock-pinned` |
| **Lyrics** | Builds `sakura-lyrics`, the Rust lyrics panel (a gated port of `lyrics.py`: same output, ~10× less CPU), into `~/.local/bin` |
| **rEFInd** *(optional)* | Installs the rEFInd boot menu with the Pixel Sakura theme (in the style of rEFInd-minimal): soft sakura gradient, flat slate logos, frosted shadowed selection card, names at the bottom centre, slate restart/shut-down buttons, exactly two entries (ARCHLINUX + WINDOWS, auto-detected even on another drive), no firmware button, 20 s timeout. Asks again before touching the boot loader. Re-run just this part any time with `refind/install-refind-theme.sh`. |

Non-interactive options:

```bash
./install.sh --all                     # everything except rEFInd
./install.sh dotfiles dock             # only specific steps
./install.sh refind                    # just the boot menu
```

Step names: `packages` `dotfiles` `wallpaper` `greeter` `dock` `lyrics` `refind`

### 4. Reboot

```bash
reboot
```

You should get: the rEFInd menu (if installed) → the sakura login screen → pick
**Hyprland** in the session list → the sakura desktop.

### 5. Optional: preview the login screen without rebooting

```bash
sddm-greeter-qt6 --test-mode --theme /usr/share/sddm/themes/sddm-astronaut-theme
```

---

## Using it

| Action | How |
|---|---|
| Open apps | `Super + Space` / `Super + R`, or click ✿ in the top-left, or the grid button in the dock |
| Terminal | `Super + Q` |
| Terminal over everything | `` Super + ` `` pulls your terminal to this workspace, maximized; press again to put it back |
| Files | `Super + E` |
| Browser | `Super + B` |
| Close window | `Super + C` |
| Workspaces | `Super + 1…0`, move window: `Super + Shift + 1…0` |
| Window switcher | `Super + Tab` / `Alt + Tab` |
| Clipboard history | `Super + H` |
| Screenshot | `Super + Shift + S` or `Shift + Print`: drag an area or click a window · `Print` full screen · `Ctrl + Print` active window. Saved to ~/Pictures/Screenshots and copied; click the notification to annotate |
| Emoji / calculator | `Super + .` / `Super + =` |
| Notifications | Click the bell in the middle of the bar. Right-click it (or `Super + Shift + N`) for **Do Not Disturb** |
| Power menu | Click ⏻ in the top-right |
| Music visualizer + lyrics on/off | `Super + Shift + M` both · `Super + Shift + P` visualizer · `Super + Shift + L` lyrics (they only show while music is playing; remembered) |
| Lyrics out of sync | `Super + Shift + ]` sooner · `Super + Shift + [` later · `Super + Shift + \` reset (remembered per song) |
| Now playing | Bar, middle: click play/pause · right-click next · middle-click previous · scroll volume |
| Pin / unpin an app in the dock | Right-click its icon in the dock |

---

## Customising

All config files are **symlinks into this repo**, so edit them normally
(e.g. `~/.config/waybar/style.css`) and then save your changes to GitHub:

```bash
cd ~/sakura-dotfiles
git add -A && git commit -m "tweak bar" && git push
```

| I want to… | Edit |
|---|---|
| Lyrics animation frame rate | `config/sakura-music/music.sh` → `LYRICS_FPS=auto` (your monitor's refresh rate) or a number 1–240; lower uses less CPU |
| Move the desktop clock up/down | `config/waybar/desktop-clock.jsonc` → `"margin-top"` (smaller = higher) |
| Change clock size/colours | `config/waybar/desktop-clock.css` → `font-size`, `color` |
| 24-hour clock | `desktop-clock.jsonc` → `"format": "{:%H:%M}"` |
| Change bar colours | `config/waybar/style.css` → the `@define-color` lines at the top |
| Change dock size / position | `config/hypr/hyprland.lua` → the `nwg-dock-hyprland` line (`-i 44` = icon size, `-mb 10` = gap from the bottom, add `-d` for auto-hide) |
| Change dock look | `config/nwg-dock-hyprland/style.css` |
| Default pinned apps | `dock/pinned` (one `.desktop` name per line; keep `dock-separator` last — it draws the divider) |
| Use the still wallpaper (lighter on battery) | `hyprland.lua` → change `pixel_sakura.gif` to `pixel_sakura_static.png` |
| Other login-screen style | `sudo sed -i 's\|^ConfigFile=.*\|ConfigFile=Themes/cyberpunk.conf\|' /usr/share/sddm/themes/sddm-astronaut-theme/metadata.desktop` (styles: `astronaut`, `black_hole`, `cyberpunk`, `hyprland_kath`, `jake_the_dog`, `japanese_aesthetic`, `pixel_sakura`, `pixel_sakura_static`, `post-apocalyptic_hacker`, `purple_leaves`) |
| Terminal greeting (fastfetch) | Add `[ -f ~/.config/fastfetch/kitty-greeting.sh ] && . ~/.config/fastfetch/kitty-greeting.sh` to `~/.bashrc`; put pictures in `~/Pictures/fastfetch/` for a random one beside the info (none = text only). Info lines: `config/fastfetch/config.jsonc` |
| Boot menu look | colours in `refind/tools/make-theme.py` → run `python3 -I refind/tools/make-theme.py`, then re-run `refind/install-refind-theme.sh` |

After editing: Hyprland reloads `hyprland.lua` by itself on save. For the bar run
`pkill -SIGUSR2 waybar` (style reload) or `pkill waybar; waybar &` (full restart).

---

## Repo layout

```
sakura-dotfiles/
├── install.sh                  installer (see above)
├── packages.txt                pacman packages
├── config/                     → linked into ~/.config/
│   ├── hypr/                   hyprland.lua (autostart, colours, blur, keybinds) + scripts
│   ├── waybar/                 top bar + desktop clock + helper scripts
│   ├── nwg-dock-hyprland/      dock style
│   ├── swaync/                 notification settings
│   ├── wofi/                   app launcher
│   ├── kitty/                  terminal + colour scheme
│   └── fastfetch/              terminal greeting (config + kitty-greeting.sh)
├── dock/pinned                 default pinned apps (copied, the dock edits it)
├── local/share/                → linked into ~/.local/share/ (dock divider icon)
├── refind/                     sakura boot-menu theme + install-refind-theme.sh
└── screenshots/
```

Not included on purpose (downloaded by the installer from the original authors instead):
the **sddm-astronaut-theme** (GPL-3.0, includes the pixel sakura wallpapers).
The fastfetch pictures are not included either (the artists allow personal use only).
The rEFInd Arch icon is recoloured from **rEFInd-minimal** (MIT) and the tool icons from **catppuccin/refind** (MIT); licences are in `refind/sakura/icons/`.

---

## Troubleshooting

**Black screen / Hyprland won't start after install**
Switch to a text console with `Ctrl + Alt + F3`, log in, and check
`hyprctl configerrors`, or restore your old config from `~/.config-backup-<date>/`.

**Login screen broken / want the old one back**
`Ctrl + Alt + F3`, log in, then e.g.
`sudo systemctl disable sddm && sudo systemctl enable gdm` (or `cosmic-greeter`, `lightdm`, …).

**Brightness doesn't show in the bar**
Waybar picks the first backlight device automatically. If you have several, add
`"device": "<name>"` to the `backlight` block in `config/waybar/config.jsonc`
(names: `ls /sys/class/backlight`).

**Wi-Fi click does nothing**
Click opens a Wi-Fi panel that talks to iwd: the Rust `sakura-wifi` when installed
(`./install.sh wifi`), otherwise `config/waybar/scripts/wifi-menu.py`; right-click opens
`iwctl` in kitty. If you use NetworkManager only, change `on-click` in
the `network` block to `nm-connection-editor`.

**A tray icon is invisible**
Some apps ship white tray icons; the bar adds a slate outline, but app settings like
Telegram's *Monochrome icon* look cleaner.

**Dual boot: Windows doesn't show in the boot menu**
- *rEFInd* finds Windows on other disks automatically.
- *systemd-boot* only sees Windows if its EFI files are on the same partition. Copy them over:
  ```bash
  sudo mkdir -p /mnt/winefi && sudo mount /dev/<windows-efi-partition> /mnt/winefi
  sudo cp -r /mnt/winefi/EFI/Microsoft /boot/EFI/ && sudo umount /mnt/winefi
  ```
- If the menu never shows up, a saved timeout of 0 may be overriding `loader.conf`:
  `sudo bootctl set-timeout ""`

**Uninstall**
Delete the links and put your backups back:
```bash
cp -r ~/.config-backup-<date>/.config/* ~/.config/
```
(then `sudo systemctl enable -f <your old display manager>` if you changed it).

---

## Credits

- Wallpaper & login theme: [Keyitdev/sddm-astronaut-theme](https://github.com/Keyitdev/sddm-astronaut-theme) (GPL-3.0)
- Boot menu style and Arch icon: [evanpurkhiser/rEFInd-minimal](https://github.com/evanpurkhiser/rEFInd-minimal) (MIT)
- Boot menu tool icons: recoloured from [catppuccin/refind](https://github.com/catppuccin/refind) (MIT)
- [Hyprland](https://hypr.land), [Waybar](https://github.com/Alexays/Waybar),
  [nwg-dock-hyprland](https://github.com/nwg-piotr/nwg-dock-hyprland),
  [SwayNotificationCenter](https://github.com/ErikReider/SwayNotificationCenter),
  [awww](https://archlinux.org/packages/extra/x86_64/awww/)
