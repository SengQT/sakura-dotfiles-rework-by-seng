#!/usr/bin/env bash
# Reminder whenever you get online (login, connect, switch network, wake): download speed from your
# Arch mirror + how long the waiting updates would take, so you don't update on slow Wi-Fi.
# It never installs anything. hyprland.lua starts `update-check.sh watch` at login.

if [[ $1 == watch ]]; then
    # a new IPv4 address on Wi-Fi/cable = connected or switched network (works with iwd, no NetworkManager)
    declare -A have
    while read -r _ dev _ addr _; do have["$dev $addr"]=1; done < <(ip -o -4 addr show)
    "$0" &                                    # already online at login
    ip -o -4 monitor address | while read -r first rest; do
        if [[ $first == Deleted ]]; then
            read -r _ dev _ addr _ <<<"$rest"; unset "have[$dev $addr]"; continue
        fi
        read -r dev _ addr _ <<<"$rest"
        [[ $dev == w* || $dev == e* ]] || continue     # not tailscale, docker, ...
        [[ -n ${have["$dev $addr"]} ]] && continue     # DHCP renewing an address we already had
        have["$dev $addr"]=1
        "$0" &
    done
    exit
fi

exec 9>"${XDG_RUNTIME_DIR:-/tmp}/update-check.lock"
flock -n 9 || exit 0                          # one run at a time

while pidof -q hyprlock; do sleep 2; done     # wait until you've unlocked, so you see the pop-up
sleep 3                                       # DHCP sets the default route just after the address
ip -4 route show default | grep -q . || exit 0   # offline: the watcher runs this again on connect

# re-rank the mirrors for this network, fastest first (root helper, allowed without password by
# /etc/sudoers.d/sakura-mirror-rank); it prints the fastest mirror and its speed
if top=$(sudo -n /usr/local/bin/sakura-mirror-rank 2>/dev/null); then
    read -r bps mirror <<<"$top"
else
    # helper not installed: measure the first mirror pacman uses, ~8 MB of the extra database, max 10 s
    mirror=$(grep -m1 '^Server' /etc/pacman.d/mirrorlist | sed 's/^Server *= *//')
    url=${mirror//\$repo/extra}; url=${url//\$arch/x86_64}
    bps=$(curl -s -o /dev/null --max-time 10 -w '%{speed_download}' "$url/extra.db")
    bps=${bps%.*}
fi
host=$(cut -d/ -f3 <<<"$mirror")

if [[ -z $bps || $bps -le 0 ]]; then
    notify-send -a "Update check" -i network-wireless-offline "Updates: no speed" "Couldn't reach $host"
    exit 0
fi
mbps=$(awk -v b="$bps" 'BEGIN { printf "%.1f", b * 8 / 1e6 }')

# checkupdates syncs a temporary copy of the package lists; your system's own are untouched
count=$(checkupdates 2>/dev/null | grep -c .)
db="${CHECKUPDATES_DB:-${TMPDIR:-/tmp}/checkup-db-$UID/}"
bytes=$(pacman -Sup --dbpath "$db" --print-format '%s' 2>/dev/null | awk '{ s += $1 } END { print s + 0 }')

if (( count == 0 )); then
    notify-send -a "Update check" -i network-wireless "Up to date" "Download: $mbps Mbps from $host"
    exit 0
fi

secs=$(( bytes / bps ))
size=$(numfmt --to=iec --suffix=B "$bytes")
eta=$(( secs >= 60 ? secs / 60 : 0 ))m$(( secs % 60 ))s
if (( secs > 600 )); then title="Updates: slow download, maybe later"; icon=dialog-warning
else title="Updates: good time to update"; icon=system-software-update; fi

notify-send -a "Update check" -i "$icon" "$title" \
    "Download: $mbps Mbps from $host\n$count updates · $size · about $eta"
