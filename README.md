<div align="center">

# ✿ Pixel Sakura

**A soft, misty cherry-blossom desktop for Arch Linux + Hyprland.**<br>
Animated wallpaper, matching login and lock screens, a frosted bar, a big desktop clock,
a macOS-style dock and 10 switchable themes. One script installs it all.

[![Arch Linux](https://img.shields.io/badge/Arch_Linux-3d495b?style=flat-square&logo=archlinux&logoColor=f2f2f0)](https://archlinux.org)
[![Hyprland 0.57+](https://img.shields.io/badge/Hyprland-0.57%2B-697f90?style=flat-square&logo=hyprland&logoColor=f2f2f0)](https://hypr.land)
[![Rust helpers](https://img.shields.io/badge/helpers-Rust-5c5f86?style=flat-square&logo=rust&logoColor=f2f2f0)](#repo-layout)
[![No AUR](https://img.shields.io/badge/AUR-not_needed-f4a7b9?style=flat-square)](packages.txt)
[![Idle RAM](https://img.shields.io/badge/idle_RAM-~425_MB-f4a08a?style=flat-square)](#hardware)

[Install](#install-on-a-new-pc--step-by-step) · [Keybinds](#using-it) · [Themes](#the-10-themes) · [Customising](#customising) · [Troubleshooting](#troubleshooting)

<img src="screenshots/desktop.png" alt="Pixel Sakura desktop: pixel-art city with cherry blossoms, big clock, frosted top bar and dock" width="100%">

</div>

```bash
git clone https://github.com/SengQT/sakura-dotfiles-rework-by-seng.git ~/sakura-dotfiles
cd ~/sakura-dotfiles && ./install.sh     # ~10–20 min, backs up your old configs first
```

## The 10 themes

<img src="screenshots/themes.svg" alt="The 10 themes sliding past in an endless loop: Pixel Sakura, Neon Rain, Matcha Falls, Ember Sunset, Frost Lake, Starfall, Aurora Night, Seaside Station, Twilight Shrine, Autumn Lake" width="100%">

On the desktop, `Super + T` opens the same choice as a carousel.

<details>
<summary><b>Look at each theme at your own pace</b> (scroll sideways, click for full size)</summary>

<pre><img src="screenshots/themes/pixel-sakura.webp" alt="Pixel Sakura: misty cherry blossoms, light pills" width="640"> <img src="screenshots/themes/neon-rain.webp" alt="Neon Rain: rainy cyberpunk night, sharp glowing edges" width="640"> <img src="screenshots/themes/matcha-falls.webp" alt="Matcha Falls: jade waterfall, soft round bubbles" width="640"> <img src="screenshots/themes/ember-sunset.webp" alt="Ember Sunset: burning dusk clouds, flat underlined bar" width="640"> <img src="screenshots/themes/frost-lake.webp" alt="Frost Lake: snowy winter lake, thin square outlines" width="640"> <img src="screenshots/themes/starfall.webp" alt="Starfall: meteor shower night, glassy capsules" width="640"> <img src="screenshots/themes/aurora-night.webp" alt="Aurora Night: northern lights over a dark valley, green glow" width="640"> <img src="screenshots/themes/seaside-station.webp" alt="Seaside Station: bright sea platform in summer, clean blue tiles" width="640"> <img src="screenshots/themes/twilight-shrine.webp" alt="Twilight Shrine: violet dusk under falling petals, lantern rims" width="640"> <img src="screenshots/themes/autumn-lake.webp" alt="Autumn Lake: golden leaves on teal water, warm paper frames" width="640"></pre>

</details>

How a theme is built, and how to make your own: [Themes](#themes).

## With or without a GPU

The installer checks for a graphics card and picks the version for you. `./install.sh --ask` lets you choose, and you can switch any time:

| | With a GPU (`./install.sh gpu`) | Light, without one (`./install.sh nogpu`) |
|---|---|---|
| Blur, shadows, window animations | Yes | Off |
| Wallpapers | Moving | Still |
| Top bar | Drawn by the graphics card | Drawn by the processor, no shadows |
| `Super + Tab` | Live window pictures | App icons |
| Extra apps *(optional)* | Same | Same |

Log out and back in after switching. The light version also suits a slow graphics card or a virtual machine, where 3D acceleration should be on:
Hyprland itself is made for a graphics card, and without any it may be slow or not start.

## What you get

| Part | What it is | Tool |
|---|---|---|
| Wallpaper | Animated pixel sakura (GIF) | [awww](https://archlinux.org/packages/extra/x86_64/awww/) |
| Login screen | The look of the theme you use, on sddm-astronaut-theme | [SDDM](https://github.com/sddm/sddm) + [sddm-astronaut-theme](https://github.com/Keyitdev/sddm-astronaut-theme) |
| Top bar | Frosted mist pills, sakura accents, notification bell in the middle; hover volume / mic / brightness and a slider panel drops below the icon | [Quickshell](https://quickshell.org) (the desktop and corner clocks stay on [Waybar](https://github.com/Alexays/Waybar)) |
| Wi-Fi panel | Click the Wi-Fi icon: connected network + networks in range, password inline, on/off, rescan, forget | GTK4 + iwd (Rust `sakura-wifi`, Python fallback) |
| Desktop clock | Big time with the date + year underneath, sits on the wallpaper | Waybar (2nd instance) |
| Corner clock | Date + time beside the dock, only while windows cover the desktop clock | Waybar (3rd instance) |
| Dock | Bottom centre, pinned apps · divider · recently opened apps | [nwg-dock-hyprland](https://github.com/nwg-piotr/nwg-dock-hyprland) |
| Notifications | Pop up top-middle, panel with close buttons + **Clear All** | [SwayNotificationCenter](https://github.com/ErikReider/SwayNotificationCenter) |
| App launcher | Slate + pink | [wofi](https://hg.sr.ht/~scoopta/wofi) |
| Terminal | "Pixel Sakura" colour scheme, frosted-glass background, fastfetch greeting | [kitty](https://sw.kovidgoyal.net/kitty/) + [fastfetch](https://github.com/fastfetch-cli/fastfetch) |
| Boot menu *(optional)* | rEFInd, minimal sakura theme: soft gradient, flat slate logos, frosted card with a drop shadow on the selection, its name (ARCHLINUX / ARCHLINUX LTS / WINDOWS) in the bottom centre, slate restart + shut-down buttons, no firmware/"BIOS" button | [rEFInd](https://www.rodsbooks.com/refind/) |

**Palette** (taken from the wallpaper)

| | | |
|---|---|---|
| Mist `#f2f2f0` | Slate `#3d495b` | Steel `#5e7181` |
| Sakura `#f4a7b9` | Branch `#5c5f86` | Sun `#f4a08a` |

---

## What's new

- **Themes recolour everything:** the Wi-Fi panel, the lock screen's password ring, the music
  visualizer's bars and the lyrics title now follow the theme too (before, they stayed Pixel Sakura).
- **One command per part:** `sakura-music run | toggle | nudge | recolor` replaces `music.sh`,
  `toggle.sh` and `lyrics-sync.sh`; `config/hypr/scripts/dock.sh` is the dock's one launch command.
- **`sakura-run`** (`~/.local/bin`) starts each helper: its Rust version when built, else the Python
  one. `SAKURA_PYTHON="lyrics wifi"` (or `all`) forces Python.
- **The Python lyrics** can now nudge the timing too (`Super + Shift + ] [ \`), like the Rust version.
- **Rust ports finished:** the temporary Python bindings used to prove each port (rust-anything
  scaffolds, ~9,500 lines) are gone. Each app keeps its port (`rust/app/src/port.rs`), the cases
  recorded from the Python (`port-cases.jsonl`, run by `cargo test`) and its report (`port-report/`).

## Requirements

- **Arch Linux** (or an Arch-based distro using `pacman`)
- **Hyprland 0.57 or newer** — this config uses Hyprland's **Lua** config format
  (`hyprland.lua`). Older Hyprland versions only read `hyprland.conf` and won't load it.
- A **UEFI** machine if you want the optional rEFInd boot menu
- For the optional **LTS backup kernel**: about 400 MB free on `/` (download included) and 200 MB on
  the boot partition. The sakura rEFInd menu gets its entry automatically; with GRUB,
  or systemd-boot without `.efi` images, you add the entry yourself (the installer tells you how)
- Internet access (the installer downloads the login-screen theme and wallpapers)

Every package comes from the official repos (`core`/`extra`) — no AUR helper needed.
The full list is in [`packages.txt`](packages.txt).

### Hardware

**Tested on:** a laptop with an AMD Ryzen 7 5800H, 16 GB RAM and a 1920×1080 144 Hz screen.
Hyprland renders on the **integrated** Radeon (Vega 8); the laptop's NVIDIA RTX 3060 stays idle,
so a dedicated graphics card is not needed.

**What the rice itself uses** (measured after a fresh boot, idle, no music playing):

| | |
|---|---|
| RAM | about **425 MB** for the whole desktop: Hyprland 145 MB, Chinese input (fcitx5) 61 MB, Xwayland 44 MB, dock 31 MB, the three Waybars 59 MB, wallpaper 18 MB, notifications + OSD 34 MB, portals 24 MB |
| CPU | about **5 % of one core** with a 10 fps theme wallpaper (Hyprland 4 %, wallpaper 1 %); about **12 %** with Pixel Sakura, whose GIF redraws more often. Animation off: close to 0 % |
| GPU | blur (3 passes) behind the terminal, bar, dock and panels; the animated wallpaper |

<details>
<summary><b>Heads-up before you install: idle RAM, speed and loading</b></summary>

- **Idle RAM grows over a session.** The ~425 MB above is right after login. The notification
  daemon (swaync) grows as notifications pile up (17 MB fresh, ~120 MB after a long day);
  restarting it (`pkill swaync; swaync &`) gets it back.
- **Your apps cost far more than the rice.** On the test laptop Telegram used ~485 MB, Firefox
  ~650 MB and each kitty window ~150 MB; the desktop is about 10 % of the total.
- **Tray applets you may not need:** on the test laptop the printer applet (~44 MB, no printers)
  and the Bluetooth applet (~57 MB; Bluetooth still works, clicking its bar icon opens the
  manager) were turned off by copying their file from `/etc/xdg/autostart/` to
  `~/.config/autostart/` with a `Hidden=true` line. Not done by the installer.
- **Chinese input** (fcitx5 + Pinyin) is about 61 MB. Don't need it? Remove the `fcitx5` line
  from `hyprland.lua` and the `custom/lang` pill from the bar.
- **Animated wallpapers** cost a little CPU (1–12 % of one core) and battery. Turn them off with
  `A` in the theme carousel (`Super + T`).
- **First pick of a new theme is slow:** its wallpaper is downloaded, then the animated version
  is made in the background (20–40 s, needs `python-pillow` + `python-numpy`). After that,
  switching takes about a second.
- **The theme carousel** opens in ~0.18 s with the Rust `sakura-theme-picker`, ~0.3 s with the
  Python fallback (GTK4 apps use OpenGL, as Vulkan took up to 1.7 s); the dock blinks once on
  every theme switch, because it has to restart to load new colours.
- **Login screen:** SDDM runs on Wayland (weston) so it quits after login instead of keeping
  Xorg in memory (~150 MB) all session. If it comes up blank, see [Troubleshooting](#troubleshooting).
- **Lock screen:** closing the lid locks with hyprlock right away, so it is already there when
  the lid opens. Without `hyprlock` installed it falls back to the slower SDDM screen (a few seconds).
- **Rust helpers are optional but faster:** `` Super + ` `` takes ~2 ms with `sakura-term`
  and ~50 ms with the Python fallback, `Super + T` ~0.18 s with `sakura-theme-picker` and ~0.3 s
  with Python (both built by `install.sh term`); the Wi-Fi panel and lyrics have Rust
  versions too (`install.sh wifi lyrics`). They need ~3 GB of disk to build (see below).
  `sakura-run` picks Rust or Python for each; `SAKURA_PYTHON="lyrics wifi"` (or `all`) forces Python.
- **Boot to login screen** is about 10 s after the kernel on the test laptop; the rEFInd menu waits
  up to 20 s for you to choose a system.

</details>

**Should run on** (estimates, not tested):

| | Minimum | Comfortable |
|---|---|---|
| CPU | any 64-bit (x86_64) dual-core | 4 cores or more |
| RAM | 4 GB | 8 GB or more |
| Graphics | integrated Intel or AMD with Mesa drivers | any recent Intel / AMD; NVIDIA works with the `nvidia-open` driver and the setup in the [Hyprland wiki](https://wiki.hypr.land/Nvidia/) |
| Disk | about 4 GB for the packages and their dependencies (measured; less if Hyprland is already installed) | + about 3 GB for the optional Rust apps (`lyrics`, `wifi`, `term` steps): 1.5 GB Rust toolchain + 1.5 GB build files, which `cargo clean` frees afterwards |

**On a weak or old machine:** use the still wallpaper, lower the blur, and make the
terminal less transparent (see [Customising](#customising)).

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

That's all. It asks for your password once, then installs everything below with no other
questions (10–20 minutes, mostly the Rust builds). At the end it asks four things: whether to add the
editor shortcuts (**Enter** = no), whether to add the LTS backup kernel (**Enter** = no), whether to add the rEFInd boot menu (**Enter** = no), and whether to reboot now (**Enter** = yes).
No `pacman -Syu` or other commands needed before or after: it updates the system itself.

<details>
<summary><b>What each install step does</b></summary>

| Step | What it does |
|---|---|
| **Mirrors** | Ranks the Arch mirrors in `system/mirror-candidates` by real download speed (up-to-date ones only) and writes `/etc/pacman.d/mirrorlist`, fastest first; your old list is kept as `mirrorlist.bak`. Installs `/usr/local/bin/sakura-mirror-rank` plus a sudo rule that lets only that command run without a password, so the update reminder can re-rank on every connect/wake. The candidates are picked for Southeast Asia: edit the file for your region |
| **Packages** | Updates the system and installs everything in `packages.txt` (`pacman -Syu`, all from the official repos, no AUR), then turns on the Bluetooth service |
| **Configs** | Links every file in `config/` into `~/.config/` (and the dock divider into `~/.local/share/`). Anything already there is **moved** to `~/.config-backup-<date>/` first, so nothing is lost. Adds the fastfetch greeting to `~/.bashrc` |
| **Graphics** | Checks for a graphics card and picks the version: full effects with one, the light version without one. See [With or without a GPU](#with-or-without-a-gpu) |
| **Wallpapers** | Downloads `pixel_sakura.gif` + `pixel_sakura_static.png` into `~/Pictures/wallpapers/` |
| **Themes** | Downloads the other 9 themes' wallpapers and makes their animated versions (about a minute, all at once), so the first switch is instant |
| **Login screen** | Installs sddm-astronaut-theme, makes a login look from each theme and a service (`sakura-login-theme`) that picks the current theme's at every boot, and makes **SDDM** your login screen (replacing GDM / cosmic-greeter / whatever you had). Runs it on Wayland (weston) via `/etc/sddm.conf.d/10-wayland.conf`, so it uses no memory after login |
| **Dock** | Copies the pinned-apps list to `~/.cache/nwg-dock-pinned`, keeping only the apps you have installed |
| **Lyrics** | Sets up Rust if needed, builds `sakura-lyrics`, the Rust lyrics panel (a gated port of `lyrics.py`: same output, ~10× less CPU), into `~/.local/bin` |
| **Wi-Fi** | Builds `sakura-wifi`, the Rust Wi-Fi panel, into `~/.local/bin`. Without it the bar uses `wifi-menu.py` (same panel, needs Python) |
| **Term** | Builds `sakura-term` (`` Super + ` `` terminal toggle, ~2 ms) and `sakura-theme-picker` (`Super + T` theme carousel, ~0.18 s) into `~/.local/bin`. Without them the Python versions run (`term-toggle.py`, `picker.py`) |
| **Update check** | Installs `/usr/local/bin/update-check` and a pacman hook that runs it after every install, update or removal (about a second). It checks dependencies, the boot image and NVIDIA driver for each kernel, missing libraries in Hyprland, SDDM and AUR programs, and the login screen, then prints `RESULT: no problems found` or what to fix before rebooting. It only warns, and can't catch bugs that show up only when the new kernel boots. Not the same as `config/hypr/scripts/update-check.sh`, which reminds you that updates are waiting |
| **Editors** *(optional)* | Makes `code`, `cursor` and `antigravity` open the current folder (an empty window in `~`) and then close the terminal. Adds one line to `~/.bashrc` that loads `config/bash/editors.sh` |
| **Extra apps** *(optional)* | The installer asks about each one: [Pinboard](https://github.com/SengQT/pinboard), a sticky note (`Super + N`); [Days Left](https://github.com/SengQT/days-left), yearly dates with the days left (`Super + D`); [Distraction Note](https://github.com/SengQT/distraction-note), write a distracting thought down for later; [Focus](https://github.com/SengQT/focus), a countdown timer next to the clock (`Super + Shift + F`). Add one later with `./install.sh pinboard`, `days-left`, `distraction-note` or `focus`. Undo: delete `~/.config/quickshell/<name>` |
| **LTS kernel** *(optional)* | Installs `linux-lts` next to your kernel (plus `nvidia-open-lts` if you use `nvidia-open`) to boot from if a new kernel won't start. Its boot image is set up like your main one, an existing `linux-lts.preset` is never changed, and the sakura rEFInd menu gets an ARCHLINUX LTS entry |
| **Quiet start** *(optional)* | `./install.sh quietboot`: Tailscale and Bluetooth are off after every start until you turn them on in the bar, and `reflector` (if you enabled it) runs after login instead of holding up the desktop on slow Wi-Fi. Undo: delete `/etc/systemd/system/tailscaled.service.d/start-off.conf`, set `AutoEnable=true` in `/etc/bluetooth/main.conf`, `sudo systemctl reenable reflector` |
| **Privacy** *(optional)* | `./install.sh privacy`: a random Wi-Fi address for each network, DNS lookups encrypted through Cloudflare or Quad9, and no announcing the laptop's name (LLMNR and mDNS, so `.local` names stop working too). It tests the DNS and removes that part if the network blocks it. Some Wi-Fi login pages may not open: delete `/etc/systemd/resolved.conf.d/privacy.conf`, then `sudo systemctl restart systemd-resolved`. Undo the Wi-Fi part: remove `AddressRandomization` from `/etc/iwd/main.conf` |
| **rEFInd** *(optional)* | Installs the rEFInd boot menu with the Pixel Sakura theme (in the style of rEFInd-minimal): soft sakura gradient, flat slate logos, frosted shadowed selection card, names at the bottom centre, slate restart/shut-down buttons, only these entries: ARCHLINUX, ARCHLINUX LTS (if `linux-lts` is installed) and WINDOWS (auto-detected even on another drive), no firmware button, 20 s timeout. Asks again before touching the boot loader. Re-run just this part any time with `refind/install-refind-theme.sh`. |

</details>

Other ways to run it:

```bash
./install.sh --ask                     # asks before every step (Enter = yes, n = skip)
./install.sh --all                     # everything except the editor shortcuts, extra apps, LTS kernel and rEFInd, no questions at all
./install.sh dotfiles dock             # only specific steps
./install.sh refind                    # just the boot menu
./install.sh lts                       # just the LTS backup kernel
./install.sh editors                   # just the editor shortcuts
./install.sh nogpu                     # light version, without a graphics card (gpu: full effects)
./install.sh pinboard focus            # just these extra apps
./install.sh quietboot privacy         # Tailscale + Bluetooth off at start, public Wi-Fi privacy
```

Step names: `mirrors` `packages` `dotfiles` `graphics` `gpu` `nogpu` `wallpaper` `themes` `greeter` `loginlooks` `dock` `lyrics` `wifi` `term` `updatecheck` `editors` `pinboard` `days-left` `distraction-note` `focus` `lts` `quietboot` `privacy` `refind`.
Running it again is safe: packages, links, wallpapers and builds already there are kept. Only the dock's pinned list is reset (the old one is saved as `~/.cache/nwg-dock-pinned.bak`).

### 4. Reboot

Say yes when the installer asks (or run `reboot`). You should get: the rEFInd menu (if installed) → the sakura login screen → pick
**Hyprland** in the session list → the sakura desktop.

### 5. Optional: preview the login screen without rebooting

```bash
sddm-greeter-qt6 --test-mode --theme /usr/share/sddm/themes/sddm-astronaut-theme
```

---

## Using it

<details open>
<summary><b>Keybinds and controls</b></summary>

| Action | How |
|---|---|
| Open apps | `Super + R`, or click ✿ in the top-left, or the grid button in the dock |
| Switch theme | `Super + T`: a carousel of the 10 themes (Pixel Sakura, Neon Rain, Matcha Falls, Ember Sunset, Frost Lake, Starfall, Aurora Night, Seaside Station, Twilight Shrine, Autumn Lake). Each has its own wallpaper, colours, bar shape, terminal colours and window borders. From a terminal: `~/.config/sakura-themes/sakura-theme neon-rain`. ← → slide (it loops), Enter applies, Esc closes. Runs `sakura-theme-picker` (Rust) when installed (`install.sh term`), else `picker.py`. Animated wallpapers on/off: `A` in the carousel, or `sakura-theme --animation off` (remembered) |
| Keyboard language | `Super + Space` switches English ⇄ Chinese (Pinyin), like Windows. The **EN / 中** pill on the right of the bar shows which one is on; click it to switch, right-click for input settings |
| Terminal | `Super + Q` |
| Terminal over everything | `` Super + ` `` pulls your terminal to this workspace, maximized; press again to put it back. Runs `sakura-term` (Rust, ~2 ms) when installed (`install.sh term`), else `term-toggle.py` |
| Files | `Super + E` |
| Browser | `Super + B` (Brave if installed, else Firefox) |
| Close window | `Super + C` (Telegram and Flicky quit fully instead of staying in the background) |
| Window layout | `Super + F` fullscreen · `Super + V` floating on/off · `Super + J` split side-by-side ⇄ stacked · `Super + P` pseudo-tile · `Super + ← → ↑ ↓` move focus · `Super` + left-drag moves a window, + right-drag resizes it |
| Workspaces | `Super + 1…9`, move window: `Super + Shift + 1…9`. `Super` + mouse wheel steps through them. The bar shows only the active workspace and the ones with windows |
| Scratchpad | `Super + S` shows / hides a hidden workspace on top of everything; `Super + Alt + S` sends the current window there |
| Lock | Close the lid: the lock screen (hyprlock: your theme's wallpaper, blurred, with the time) is already up when you open it; type your password and press Enter. It also locks before any sleep (hypridle). Without hyprlock installed, the lid falls back to the sakura login screen |
| Window switcher | Hold `Super` (or `Alt`) and tap `Tab`: a picture of every window except the scratchpad, in workspace order, hidden ones last. Let go to switch, or click one; add `Shift` to go backwards, `Esc` to stay where you are |
| Clipboard history | Type `clipboard` in a terminal, search, press Enter to copy it again (`clipboard <word>` starts with a search) |
| Hide a window | `Super + H` keeps it running in the background. Its icon sits in the top bar next to the keyboard icon; click it, or pick the window with `Super + Tab`, to bring it back to the workspace you are on. Flicky hides its own way: `Super + A` brings it back |
| Screenshot | `Super + Shift + S` or `Shift + Print`: drag an area or click a window · `Print` full screen · `Ctrl + Print` active window. Saved to ~/Pictures/Screenshots and copied; click the notification to annotate |
| Emoji / calculator | `Super + .` / `Super + =` |
| Task manager | `Ctrl + Shift + Esc` opens Mission Center: pick an app, **End Task** |
| Update reminder | Whenever you get online (login, connect, switch network, wake) the mirrors are re-ranked and a notification shows the download speed, how many updates are waiting, their size and about how long they'd take. It never installs anything: update yourself (`sudo pacman -Syu`) when it says it's a good time |
| Tray icons | Click one to jump to that app's window, even on another workspace; click again to hide it to the tray. Right-click for its menu |
| Notifications | Click the bell in the middle of the bar. Right-click it (or `Super + Shift + N`) for **Do Not Disturb** |
| Wi-Fi | Click the Wi-Fi icon for the network panel (click a network to connect); right-click opens `iwctl` |
| Volume / mic / brightness | Hover the icon and a slider panel drops below it (drag it, or scroll; the speaker panel has a Mixer button). Volume: click opens the mixer (`pavucontrol`), right-click mutes. Mic: click mutes. Scroll on an icon adjusts it. The laptop's volume, mute, mic, brightness and play/pause/next/previous keys work too, also on the lock screen |
| GPU boost | `Super + G`, or click the speedometer in the bar: **ON** is full NVIDIA speed, **OFF** is the cooler limit. Hidden until you do the [GPU boost setup](#gpu-boost-optional) |
| Terminal transparency | In kitty: `Ctrl + Shift + A`, then `M` more see-through · `L` less · `1` solid |
| Power menu | Click ⏻ in the top-right. Shortcuts: `Super + Shift + R` restart, `Super + Shift + X` shut down; both ask first (Enter to confirm, Esc to cancel) |
| Music visualizer + lyrics on/off | `Super + Shift + M` both · `Super + Shift + P` visualizer · `Super + Shift + L` lyrics (they only show while music is playing; remembered) |
| Lyrics out of sync | `Super + Shift + ]` sooner · `Super + Shift + [` later · `Super + Shift + \` reset (remembered per song) |
| Now playing | Bar, middle: click play/pause · right-click next · middle-click previous · scroll volume |
| Pin / unpin an app in the dock | Right-click its icon in the dock |

</details>

---

## Customising

All config files are **symlinks into this repo**, so edit them normally
(e.g. `~/.config/waybar/style.css`) and then save your changes to GitHub:

```bash
cd ~/sakura-dotfiles
git add -A && git commit -m "tweak bar" && git push
```

<details>
<summary><b>Where to change what</b></summary>

| I want to… | Edit |
|---|---|
| Lyrics animation frame rate | `config/sakura-music/sakura-music` → `LYRICS_FPS=auto` (your monitor's refresh rate) or a number 1–240; lower uses less CPU |
| Move the desktop clock up/down | `config/waybar/desktop-clock.jsonc` → `"margin-top"` (smaller = higher) |
| Change clock size/colours | `config/waybar/desktop-clock.css` → `font-size`, `color` |
| 24-hour clock | `desktop-clock.jsonc` → `"format": "{:%H:%M}"` (drops the AM/PM) (corner clock: `%I:%M %p` → `%H:%M` in `config/waybar/scripts/corner-clock.sh`) |
| Corner clock size / position | `config/waybar/corner-clock.jsonc` → `"height"` (the dock's height, 57) and `"margin-bottom"` (minus the dock's height, -57); change both if you resize the dock |
| Terminal transparency | `config/kitty/kitty.conf` → `background_opacity` (1.0 = solid) |
| Blur strength (lower = lighter on the GPU) | `config/hypr/hyprland.lua` → `blur` → `size` and `passes` |
| Change bar colours | the theme's `colors.css`, e.g. `config/sakura-themes/neon-rain/colors.css` (see [Themes](#themes)); the bar's layout is in `config/quickshell/sakura-bar/Bar.qml` (the bar's shape per theme: `bar.json`) |
| Change dock size / position | `config/hypr/scripts/dock.sh` → the `nwg-dock-hyprland` line (`-i 44` = icon size, `-mb 10` = gap from the bottom, add `-d` for auto-hide) |
| Change dock look | `config/nwg-dock-hyprland/style.css` (colours come from the theme; restart the dock or switch theme to see changes) |
| Default pinned apps | `dock/pinned` (one `.desktop` name per line; keep `dock-separator` last — it draws the divider) |
| Use the still wallpaper (lighter on battery) | `A` in the theme carousel, or `~/.config/sakura-themes/sakura-theme --animation off` (every theme, remembered) |
| Lock screen look | `config/hypr/hyprlock.conf` (background is the current theme's still wallpaper, blurred). Lock after being idle: add a `listener` block with a `timeout` to `config/hypr/hypridle.conf` (none by default; it only locks on lid close and before sleep) |
| Chinese input / other languages | `fcitx5-configtool` (right-click the EN/中 pill), or `config/fcitx5/profile`. Don't need it? Remove the `fcitx5` line from `hyprland.lua` and the EN/中 `Pill` from `config/quickshell/sakura-bar/Bar.qml` |
| Login screen follows the theme | On: `./install.sh loginlooks`. Off: `sudo systemctl disable sakura-login-theme` keeps the current look |
| Other login-screen style | `sudo sed -i 's\|^ConfigFile=.*\|ConfigFile=Themes/cyberpunk.conf\|' /usr/share/sddm/themes/sddm-astronaut-theme/metadata.desktop` (styles: `astronaut`, `black_hole`, `cyberpunk`, `hyprland_kath`, `jake_the_dog`, `japanese_aesthetic`, `pixel_sakura`, `pixel_sakura_static`, `post-apocalyptic_hacker`, `purple_leaves`) |
| Terminal greeting (fastfetch) | Add `[ -f ~/.config/fastfetch/kitty-greeting.sh ] && . ~/.config/fastfetch/kitty-greeting.sh` to `~/.bashrc`; put pictures in `~/Pictures/fastfetch/` for a random one beside the info (none = text only). Info lines: `config/fastfetch/config.jsonc` |
| Editor shortcuts (`code`, `cursor`, `antigravity` close the terminal) | On: `./install.sh editors`, then open a new terminal. Off: delete the `editors.sh` line from `~/.bashrc`. The terminal stays open if `code` or `cursor` fails to start, when you pass an option (`code --wait`), and in an editor's own terminal. Closing it also stops background jobs started there |
| Boot menu look | colours in `refind/tools/make-theme.py` → run `python3 -I refind/tools/make-theme.py`, then re-run `refind/install-refind-theme.sh` |

</details>

How the Rust helpers were checked against the Python versions: `config/*/rust/DECISIONS.md` and each `rust/app/port-report/REPORT.md`; `cargo test` in a `rust/app` replays the cases recorded from the Python.

After editing: Hyprland reloads `hyprland.lua` by itself on save. For the bar (Quickshell) it reloads itself when you save a file in
`~/.config/quickshell/sakura-bar`; to restart it: `pkill -x qs; env QS_ICON_THEME=Adwaita qs -c sakura-bar &`.
The clocks are Waybar: `pkill -SIGUSR2 waybar` reloads their style.
The old Waybar top bar is still in `config/waybar/config.jsonc`: to go back, start `waybar` instead of `qs -c sakura-bar` in `hyprland.lua`.

---

### GPU boost (optional)

For an NVIDIA laptop that you want cool by default and fast on request. `install.sh` doesn't set this up. Create these files as root, with your own clock limit and username:

`/etc/systemd/system/gpu-cool.service`

```ini
[Unit]
Description=Limit NVIDIA GPU clock to reduce heat
Conflicts=nvidia-powerd.service
After=nvidia-powerd.service

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/bin/nvidia-smi --lock-gpu-clocks=210,1000
ExecStop=/usr/bin/nvidia-smi --reset-gpu-clocks
TimeoutStartSec=15
TimeoutStopSec=15

[Install]
WantedBy=multi-user.target
```

`/etc/systemd/system/nvidia-powerd.service.d/boost.conf` (without it, the boost can only be turned on 5 times per boot)

```ini
[Unit]
StartLimitIntervalSec=60
```

`/etc/sudoers.d/gpu-boost` (check it with `visudo -cf`; it allows only these two commands without a password)

```
YOUR_USERNAME ALL=(root) NOPASSWD: /usr/bin/systemctl start nvidia-powerd.service, /usr/bin/systemctl start gpu-cool.service
```

Then run `sudo systemctl disable nvidia-powerd` and `sudo systemctl enable --now gpu-cool`. The boost is off after every restart.

### Themes

Each theme is a folder in `config/sakura-themes/`:

| File | What it sets |
|---|---|
| `colors.css` | the palette (`@define-color`), used by the bar, both clocks, the dock, wofi, Files and the Wi-Fi panel; the lock screen and the lyrics title take colours from it through `sakura-theme --color <name>` |
| `design.css` | the clocks' shape: radius, borders, shadows (loaded after `waybar/base.css`) |
| `bar.json` | the top bar's shape: radius, opacity, border, underline, glow, padding (read by `quickshell/sakura-bar/Theme.qml`) |
| `kitty.conf` | terminal colours |
| `hypr.lua` | window border colours (also the music visualizer's gradient), border size, rounding, gaps |
| `theme.conf` | name, description and wallpaper. All except Pixel Sakura have animated wallpapers: a still picture (`STILL`, downloaded from `WALLPAPER_URL` the first time you pick the theme; personal use only, not in this repo) plus an `EFFECT` (rain, snow, motes, embers, stars, petals, leaves) that `animate.py` turns into a looping GIF in the background. Delete the `.gif` in ~/Pictures/wallpapers to make it again |

To make your own, copy a folder, edit it, and pick it with `Super + T`.
`~/.config/sakura-themes/current` is a link to the active theme (`sakura-theme` keeps it there, Pixel Sakura
if none was picked). A switch reloads every surface; the login screen (SDDM)
follows at the next boot. After adding or changing a theme, run `./install.sh loginlooks` to update it.

## Repo layout

```
sakura-dotfiles/
├── install.sh                  installer (see above)
├── packages.txt                pacman packages
├── config/                     → linked into ~/.config/
│   ├── hypr/                   hyprland.lua (autostart, colours, blur, keybinds), hyprlock/hypridle (lock), scripts incl. dock.sh (rust/ = sakura-term)
│   ├── sakura-themes/          the 10 themes, sakura-theme switcher, picker.py carousel (rust/ = sakura-theme-picker), animate.py
│   ├── sakura-music/           music visualizer + lyrics: sakura-music command, cava.conf, lyrics.py (rust/ = sakura-lyrics)
│   ├── fcitx5/                 Chinese (Pinyin) input: English ⇄ 中 with Super + Space
│   ├── autostart/              hides fcitx5's own autostart entry (hyprland.lua starts it)
│   ├── quickshell/sakura-bar/  top bar (Quickshell/QML): Bar.qml, hover panels, theme loader
│   ├── waybar/                 desktop + corner clocks, Wi-Fi panel (rust/ = sakura-wifi), helper scripts, old Waybar top bar
│   ├── nwg-dock-hyprland/      dock style
│   ├── swaync/                 notification settings
│   ├── wofi/                   app launcher
│   ├── kitty/                  terminal + colour scheme
│   ├── bash/                   optional editor shortcuts (editors.sh)
│   └── fastfetch/              terminal greeting (config + kitty-greeting.sh)
├── dock/pinned                 default pinned apps (copied, the dock edits it)
├── system/                     root files: sakura-mirror-rank + mirror-candidates (`install.sh mirrors`), update-check + its pacman hook (`updatecheck`), sakura-login-theme + its service (`loginlooks`), test-login-looks, test-gpu-boost and test-window-keys.lua (run by `.verify.sh`)
├── local/                      → linked into ~/.local/ (bin/sakura-run, the dock divider icon)
├── rust/port_cases.rs          replays the recorded Python cases in the Rust apps' tests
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

**Login screen blank after the Wayland switch**
The login screen runs on Wayland (weston) so it can exit after login. On AMD/Intel + NVIDIA
laptops, weston 16 draws with NVIDIA and the screen stays blank (`journalctl -b | grep dmabuf`
shows `Failed to import dmabuf`); the installer now forces Mesa there, so re-run it, or add
`env __EGL_VENDOR_LIBRARY_FILENAMES=/usr/share/glvnd/egl_vendor.d/50_mesa.json ` in front of
`weston` in `/etc/sddm.conf.d/10-wayland.conf`. If it still stays blank:
`Ctrl + Alt + F3`, log in, run `sudo rm /etc/sddm.conf.d/10-wayland.conf && sudo systemctl restart sddm`
to go back to the Xorg login screen.

**Login screen broken / want the old one back**
`Ctrl + Alt + F3`, log in, then e.g.
`sudo systemctl disable sddm && sudo systemctl enable gdm` (or `cosmic-greeter`, `lightdm`, …).

**Can't type Chinese in Brave, VS Code or Discord**
These Chromium/Electron apps only take input-method text on Wayland when started with
`--enable-wayland-ime` (add it to their `.desktop` file or `~/.config/<app>-flags.conf`). GTK and Qt apps,
kitty and Firefox work as they are. Chinese also only switches on while a text box is focused.

**Brightness doesn't show in the bar**
The bar uses `brightnessctl`, which picks the first backlight device. If you have several, set the device
in `Sys.qml` (`brightnessctl -d <name>`; names: `ls /sys/class/backlight`).

**Wi-Fi click does nothing**
Click opens a Wi-Fi panel that talks to iwd: the Rust `sakura-wifi` when installed
(`./install.sh wifi`), otherwise `config/waybar/scripts/wifi-menu.py`; right-click opens
`iwctl` in kitty. If you use NetworkManager only, change the click action of the Wi-Fi
`Control` in `config/quickshell/sakura-bar/Bar.qml` (and `scripts/net.sh`, which asks iwd) to `nm-connection-editor`.

**A tray icon is invisible**
Some apps ship white tray icons; the bar adds a slate outline, but app settings like
Telegram's *Monochrome icon* look cleaner.

**A new kernel is missing from the rEFInd menu**
The sakura menu shows a fixed list. After installing `linux-lts` yourself, run
`refind/install-refind-theme.sh` to add it (`./install.sh lts` does this for you).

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
- Theme wallpapers (all except Pixel Sakura): from
  [wallhaven.cc](https://wallhaven.cc), downloaded on first use; the files are not included, the pictures above only show the desktop with them (links in each `theme.conf`)
- Boot menu style and Arch icon: [evanpurkhiser/rEFInd-minimal](https://github.com/evanpurkhiser/rEFInd-minimal) (MIT)
- Boot menu tool icons: recoloured from [catppuccin/refind](https://github.com/catppuccin/refind) (MIT)
- [Hyprland](https://hypr.land), [Waybar](https://github.com/Alexays/Waybar),
  [nwg-dock-hyprland](https://github.com/nwg-piotr/nwg-dock-hyprland),
  [SwayNotificationCenter](https://github.com/ErikReider/SwayNotificationCenter),
  [awww](https://archlinux.org/packages/extra/x86_64/awww/)
